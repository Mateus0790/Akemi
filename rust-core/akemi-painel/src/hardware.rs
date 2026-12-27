//! Detecção do PC e classificação em faixas, para recomendar modelo local
//! ou nuvem sem o usuário precisar entender RAM, VRAM ou disco.

use std::path::Path;
use std::process::Command;

/// Faixa do computador, do mais fraco ao mais forte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    /// Pouca memória, pouco disco ou PC muito fraco: nuvem (ex.: NVIDIA NIM).
    CloudRecommended,
    /// Sem placa útil: modelo pequeno na CPU.
    CpuOnly,
    /// Placa com VRAM mediana.
    MidGpu,
    /// Placa com bastante VRAM.
    StrongGpu,
}

impl Tier {
    /// Texto curto em português, para o painel.
    pub fn label_pt(self) -> &'static str {
        match self {
            Tier::CloudRecommended => "melhor usar a nuvem",
            Tier::CpuOnly => "dá para um modelo pequeno neste PC",
            Tier::MidGpu => "placa de vídeo mediana",
            Tier::StrongGpu => "placa de vídeo forte",
        }
    }
}

/// Números do PC. Testes montam isto na mão; `detect` lê a máquina.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardwareInfo {
    pub total_ram_bytes: u64,
    pub available_ram_bytes: u64,
    pub cpu_cores: u32,
    pub free_disk_bytes: u64,
    pub gpu_name: Option<String>,
    pub vram_total_bytes: Option<u64>,
    pub vram_free_bytes: Option<u64>,
}

impl HardwareInfo {
    pub fn vram_bytes(&self) -> u64 {
        self.vram_free_bytes.or(self.vram_total_bytes).unwrap_or(0)
    }

    pub fn has_gpu(&self) -> bool {
        self.vram_total_bytes.unwrap_or(0) >= 2 * GIB || self.vram_bytes() >= 2 * GIB
    }

    /// Frase amigável: "16 GB de memória, 8 núcleos, placa NVIDIA … com 8 GB".
    pub fn summary_pt(&self) -> String {
        let mut parts = vec![
            format!("{} de memória", fmt_gb(self.total_ram_bytes)),
            format!(
                "{} núcleo{}",
                self.cpu_cores,
                if self.cpu_cores == 1 { "" } else { "s" }
            ),
            format!("{} livres no disco", fmt_gb(self.free_disk_bytes)),
        ];
        match (&self.gpu_name, self.vram_total_bytes) {
            (Some(name), Some(vram)) if vram > 0 => {
                parts.push(format!("placa {name} com {}", fmt_gb(vram)));
            }
            (Some(name), _) => parts.push(format!("placa {name}")),
            _ => parts.push("sem placa de vídeo dedicada".into()),
        }
        parts.join(" · ")
    }
}

pub const GIB: u64 = 1024 * 1024 * 1024;
pub const MIB: u64 = 1024 * 1024;

pub fn fmt_gb(bytes: u64) -> String {
    let gb = bytes as f64 / GIB as f64;
    if gb >= 10.0 {
        format!("{gb:.0} GB")
    } else {
        format!("{gb:.1} GB")
    }
}

/// Classifica o PC. Os limites são conservadores: conversa em tempo real
/// precisa de folga, não só de "o modelo cabe no disco".
pub fn classify(hw: &HardwareInfo) -> Tier {
    if hw.total_ram_bytes < 8 * GIB
        || hw.available_ram_bytes < 3 * GIB
        || hw.free_disk_bytes < 3 * GIB
        || (hw.cpu_cores < 4 && hw.total_ram_bytes < 12 * GIB && !hw.has_gpu())
    {
        return Tier::CloudRecommended;
    }
    let vram = hw.vram_total_bytes.unwrap_or(0);
    if vram >= 10 * GIB {
        Tier::StrongGpu
    } else if vram >= 4 * GIB {
        Tier::MidGpu
    } else if hw.total_ram_bytes >= 8 * GIB {
        Tier::CpuOnly
    } else {
        Tier::CloudRecommended
    }
}

/// Lê RAM, núcleos, disco e GPU. Em CI/Linux sem GPU devolve zeros seguros
/// em vez de falhar.
pub fn detect(data_dir: &Path) -> HardwareInfo {
    let (total_ram, available_ram) = detect_ram();
    let cpu_cores = std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(1);
    let free_disk_bytes = detect_free_disk(data_dir);
    let (gpu_name, vram_total, vram_free) = detect_gpu();
    HardwareInfo {
        total_ram_bytes: total_ram,
        available_ram_bytes: available_ram,
        cpu_cores,
        free_disk_bytes,
        gpu_name,
        vram_total_bytes: vram_total,
        vram_free_bytes: vram_free,
    }
}

fn detect_ram() -> (u64, u64) {
    #[cfg(windows)]
    {
        if let Some(pair) = ram_windows() {
            return pair;
        }
    }
    #[cfg(target_os = "linux")]
    {
        if let Some(pair) = ram_linux() {
            return pair;
        }
    }
    (0, 0)
}

#[cfg(windows)]
fn ram_windows() -> Option<(u64, u64)> {
    // Get-CimInstance devolve KB.
    let out = run_capture(
        "powershell",
        &[
            "-NoProfile",
            "-Command",
            "$o=Get-CimInstance Win32_OperatingSystem; '{0} {1}' -f $o.TotalVisibleMemorySize,$o.FreePhysicalMemory",
        ],
    )?;
    let mut parts = out.split_whitespace();
    let total_kb: u64 = parts.next()?.parse().ok()?;
    let free_kb: u64 = parts.next()?.parse().ok()?;
    Some((total_kb * 1024, free_kb * 1024))
}

#[cfg(target_os = "linux")]
fn ram_linux() -> Option<(u64, u64)> {
    let text = std::fs::read_to_string("/proc/meminfo").ok()?;
    let mut total = None;
    let mut avail = None;
    for line in text.lines() {
        if let Some(v) = meminfo_kb(line, "MemTotal:") {
            total = Some(v * 1024);
        } else if let Some(v) = meminfo_kb(line, "MemAvailable:") {
            avail = Some(v * 1024);
        }
    }
    Some((total?, avail.unwrap_or(total?)))
}

#[cfg(target_os = "linux")]
fn meminfo_kb(line: &str, key: &str) -> Option<u64> {
    let rest = line.strip_prefix(key)?;
    rest.split_whitespace().next()?.parse().ok()
}

fn detect_free_disk(path: &Path) -> u64 {
    #[cfg(windows)]
    {
        if let Some(n) = disk_windows(path) {
            return n;
        }
    }
    #[cfg(not(windows))]
    {
        if let Some(n) = disk_unix(path) {
            return n;
        }
    }
    0
}

#[cfg(windows)]
fn disk_windows(path: &Path) -> Option<u64> {
    let drive = path
        .canonicalize()
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .chars()
        .next()
        .unwrap_or('C');
    let letter = drive.to_ascii_uppercase();
    let script = format!("(Get-PSDrive -Name '{letter}').Free");
    let out = run_capture("powershell", &["-NoProfile", "-Command", &script])?;
    out.trim().parse().ok()
}

#[cfg(not(windows))]
fn disk_unix(path: &Path) -> Option<u64> {
    let target = if path.exists() {
        path.to_path_buf()
    } else {
        path.parent().unwrap_or(path).to_path_buf()
    };
    let out = run_capture("df", &["-Pk", &target.to_string_lossy()])?;
    let line = out.lines().nth(1)?;
    let avail_kb: u64 = line.split_whitespace().nth(3)?.parse().ok()?;
    Some(avail_kb * 1024)
}

fn detect_gpu() -> (Option<String>, Option<u64>, Option<u64>) {
    if let Some(info) = gpu_nvidia_smi() {
        return info;
    }
    #[cfg(windows)]
    {
        if let Some(info) = gpu_wmi() {
            return info;
        }
        if let Some(info) = gpu_dxgi_fallback() {
            return info;
        }
    }
    (None, None, None)
}

fn gpu_nvidia_smi() -> Option<(Option<String>, Option<u64>, Option<u64>)> {
    let out = run_capture(
        "nvidia-smi",
        &[
            "--query-gpu=name,memory.total,memory.free",
            "--format=csv,noheader,nounits",
        ],
    )?;
    parse_nvidia_smi(&out)
}

/// `nome, total_MiB, livre_MiB` — público para os testes.
pub fn parse_nvidia_smi(out: &str) -> Option<(Option<String>, Option<u64>, Option<u64>)> {
    let line = out.lines().find(|l| !l.trim().is_empty())?;
    let cols: Vec<&str> = line.split(',').map(str::trim).collect();
    if cols.len() < 2 {
        return None;
    }
    let name = cols[0].to_string();
    let total = cols[1].parse::<f64>().ok().map(|m| (m * MIB as f64) as u64);
    let free = cols
        .get(2)
        .and_then(|s| s.parse::<f64>().ok())
        .map(|m| (m * MIB as f64) as u64);
    Some((Some(name), total, free))
}

#[cfg(windows)]
fn gpu_wmi() -> Option<(Option<String>, Option<u64>, Option<u64>)> {
    let out = run_capture(
        "powershell",
        &[
            "-NoProfile",
            "-Command",
            "Get-CimInstance Win32_VideoController | Select-Object -First 1 Name,AdapterRAM | ForEach-Object { '{0}|{1}' -f $_.Name,$_.AdapterRAM }",
        ],
    )?;
    parse_wmi_gpu(&out)
}

/// `Nome|AdapterRAM` (AdapterRAM em bytes; o WMI mente acima de 4 GB).
#[cfg(any(windows, test))]
pub fn parse_wmi_gpu(out: &str) -> Option<(Option<String>, Option<u64>, Option<u64>)> {
    let line = out.lines().find(|l| l.contains('|'))?;
    let (name, ram) = line.split_once('|')?;
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    let vram = ram.trim().parse::<u64>().ok().filter(|n| *n > 0);
    Some((Some(name.to_string()), vram, vram))
}

#[cfg(windows)]
fn gpu_dxgi_fallback() -> Option<(Option<String>, Option<u64>, Option<u64>)> {
    // Sem crate extra: o nome da placa pelo registro, VRAM desconhecida.
    let out = run_capture(
        "powershell",
        &[
            "-NoProfile",
            "-Command",
            "(Get-CimInstance Win32_VideoController | Select-Object -First 1 -ExpandProperty Name)",
        ],
    )?;
    let name = out.trim();
    if name.is_empty() {
        None
    } else {
        Some((Some(name.to_string()), None, None))
    }
}

fn run_capture(program: &str, args: &[&str]) -> Option<String> {
    let mut cmd = Command::new(program);
    cmd.args(args);
    hide_window(&mut cmd);
    let output = cmd.output().ok()?;
    if !output.status.success() && output.stdout.is_empty() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

pub fn hide_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hw(ram_gb: u64, avail_gb: u64, cores: u32, disk_gb: u64, vram_gb: Option<u64>) -> HardwareInfo {
        HardwareInfo {
            total_ram_bytes: ram_gb * GIB,
            available_ram_bytes: avail_gb * GIB,
            cpu_cores: cores,
            free_disk_bytes: disk_gb * GIB,
            gpu_name: vram_gb.map(|_| "GPU".into()),
            vram_total_bytes: vram_gb.map(|g| g * GIB),
            vram_free_bytes: vram_gb.map(|g| g * GIB),
        }
    }

    #[test]
    fn weak_pc_recommends_cloud() {
        assert_eq!(classify(&hw(4, 2, 2, 20, None)), Tier::CloudRecommended);
        assert_eq!(classify(&hw(16, 2, 8, 40, Some(8))), Tier::CloudRecommended);
        assert_eq!(classify(&hw(16, 8, 8, 2, Some(8))), Tier::CloudRecommended);
    }

    #[test]
    fn cpu_only_without_useful_gpu() {
        assert_eq!(classify(&hw(16, 10, 8, 40, None)), Tier::CpuOnly);
        assert_eq!(classify(&hw(16, 10, 8, 40, Some(2))), Tier::CpuOnly);
    }

    #[test]
    fn mid_and_strong_gpu() {
        assert_eq!(classify(&hw(16, 10, 8, 40, Some(6))), Tier::MidGpu);
        assert_eq!(classify(&hw(32, 20, 12, 80, Some(8))), Tier::MidGpu);
        assert_eq!(classify(&hw(32, 20, 12, 80, Some(12))), Tier::StrongGpu);
        assert_eq!(classify(&hw(64, 40, 16, 200, Some(24))), Tier::StrongGpu);
    }

    #[test]
    fn parse_nvidia_and_wmi() {
        let parsed = parse_nvidia_smi("NVIDIA GeForce RTX 3060, 12288, 11000\n").unwrap();
        assert_eq!(parsed.0.as_deref(), Some("NVIDIA GeForce RTX 3060"));
        assert_eq!(parsed.1, Some(12288 * MIB));
        let wmi = parse_wmi_gpu("Intel UHD Graphics|1073741824\n").unwrap();
        assert_eq!(wmi.0.as_deref(), Some("Intel UHD Graphics"));
        assert_eq!(wmi.1, Some(1073741824));
    }

    #[test]
    fn detect_never_panics() {
        let info = detect(Path::new("."));
        assert!(info.cpu_cores >= 1);
        let _ = classify(&info);
        let _ = info.summary_pt();
    }
}
