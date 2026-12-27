//! Sidecar do llama-server: pastas, comando, download e ciclo de vida.
//! No Windows o processo sobe sem janela (`CREATE_NO_WINDOW`).

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::hardware::{hide_window, HardwareInfo, Tier};
use crate::models::{download_url, CatalogModel};

pub const DEFAULT_PORT: u16 = 8080;
pub const LOCAL_ALIAS: &str = "akemi-local";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidecarPaths {
    pub root: PathBuf,
    pub bin_dir: PathBuf,
    pub models_dir: PathBuf,
    pub server_bin: PathBuf,
}

impl SidecarPaths {
    pub fn from_data_dir(data_dir: &Path) -> Self {
        let root = data_dir.join("llm");
        let bin_dir = root.join("bin");
        let models_dir = root.join("models");
        let name = if cfg!(windows) {
            "llama-server.exe"
        } else {
            "llama-server"
        };
        Self {
            server_bin: bin_dir.join(name),
            root,
            bin_dir,
            models_dir,
        }
    }

    pub fn model_path(&self, model: &CatalogModel) -> PathBuf {
        self.models_dir.join(&model.filename)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchPlan {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub host: String,
    pub port: u16,
}

impl LaunchPlan {
    pub fn base_url(&self) -> String {
        format!("http://{}:{}/v1", self.host, self.port)
    }
}

/// Camadas na GPU conforme a faixa do PC. O painel grava o mesmo número.
pub fn gpu_layers_for(tier: Tier) -> i32 {
    match tier {
        Tier::CloudRecommended | Tier::CpuOnly => 0,
        Tier::MidGpu => 32,
        Tier::StrongGpu => 99,
    }
}

/// Monta a linha de comando do llama-server (OpenAI-compatible em /v1).
pub fn build_command(paths: &SidecarPaths, model_path: &Path, hw: &HardwareInfo, tier: Tier, port: u16) -> LaunchPlan {
    let gpu_layers = gpu_layers_for(tier);
    let threads = hw.cpu_cores.clamp(1, 8);
    let ctx = match tier {
        Tier::StrongGpu => 8192,
        Tier::MidGpu => 4096,
        _ => 2048,
    };
    let mut args = vec![
        "--model".into(),
        model_path.to_string_lossy().into_owned(),
        "--host".into(),
        "127.0.0.1".into(),
        "--port".into(),
        port.to_string(),
        "--alias".into(),
        LOCAL_ALIAS.into(),
        "--ctx-size".into(),
        ctx.to_string(),
        "--threads".into(),
        threads.to_string(),
        "--n-gpu-layers".into(),
        gpu_layers.to_string(),
    ];
    if gpu_layers == 0 {
        args.push("--no-mmap".into());
    }
    let _ = paths;
    LaunchPlan {
        program: paths.server_bin.clone(),
        args,
        host: "127.0.0.1".into(),
        port,
    }
}

pub fn locate_server(paths: &SidecarPaths) -> Option<PathBuf> {
    if paths.server_bin.is_file() {
        return Some(paths.server_bin.clone());
    }
    if let Ok(entries) = fs::read_dir(&paths.bin_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name.eq_ignore_ascii_case("llama-server.exe") || name == "llama-server" {
                return Some(p);
            }
            if p.is_dir() {
                let nested = p.join(if cfg!(windows) {
                    "llama-server.exe"
                } else {
                    "llama-server"
                });
                if nested.is_file() {
                    return Some(nested);
                }
            }
        }
    }
    which_in_path()
}

fn which_in_path() -> Option<PathBuf> {
    let name = if cfg!(windows) {
        "llama-server.exe"
    } else {
        "llama-server"
    };
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Nome do zip oficial do llama.cpp para este PC.
pub fn release_asset_name(os: &str, arch: &str, nvidia: bool, tag: &str) -> String {
    let arch = if arch.contains("aarch64") || arch.contains("arm") {
        "arm64"
    } else {
        "x64"
    };
    match os {
        "windows" if nvidia => format!("llama-{tag}-bin-win-cuda-12.4-x64.zip"),
        "windows" => format!("llama-{tag}-bin-win-cpu-{arch}.zip"),
        "macos" => format!("llama-{tag}-bin-macos-{arch}.tar.gz"),
        "linux" if nvidia => format!("llama-{tag}-bin-ubuntu-x64.tar.gz"),
        _ => format!("llama-{tag}-bin-ubuntu-{arch}.tar.gz"),
    }
}

pub fn current_os() -> &'static str {
    if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    }
}

#[derive(Debug, Clone)]
pub enum JobStatus {
    Idle,
    Working { label: String, done: u64, total: u64 },
    Ready(String),
    Failed(String),
}

pub struct Sidecar {
    pub paths: SidecarPaths,
    child: Option<Child>,
    pub port: u16,
}

impl Sidecar {
    pub fn new(data_dir: &Path) -> Self {
        Self::with_port(data_dir, DEFAULT_PORT)
    }

    pub fn with_port(data_dir: &Path, port: u16) -> Self {
        Self {
            paths: SidecarPaths::from_data_dir(data_dir),
            child: None,
            port: if port == 0 { DEFAULT_PORT } else { port },
        }
    }

    pub fn is_running(&mut self) -> bool {
        if let Some(child) = self.child.as_mut() {
            match child.try_wait() {
                Ok(None) => return true,
                Ok(Some(_)) | Err(_) => {
                    self.child = None;
                }
            }
        }
        health_ok(self.port)
    }

    pub fn start(&mut self, model_path: &Path, hw: &HardwareInfo, tier: Tier) -> Result<String, String> {
        if self.is_running() {
            return Ok(format!("já estava ligado em {}", self.endpoint()));
        }
        let bin = locate_server(&self.paths).ok_or("ainda não baixei o motor local")?;
        if !model_path.is_file() {
            return Err("o modelo ainda não está no disco".into());
        }
        fs::create_dir_all(&self.paths.root).map_err(|e| e.to_string())?;
        let mut plan = build_command(&self.paths, model_path, hw, tier, self.port);
        plan.program = bin;
        let _url = plan.base_url();
        let mut cmd = Command::new(&plan.program);
        cmd.args(&plan.args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        hide_window(&mut cmd);
        let child = cmd.spawn().map_err(|e| format!("não liguei o motor local: {e}"))?;
        self.child = Some(child);
        wait_for_health(self.child.as_mut().unwrap(), self.port, 40)?;
        Ok(format!("cérebro local ligado em {}", self.endpoint()))
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    pub fn endpoint(&self) -> String {
        format!("http://127.0.0.1:{}/v1", self.port)
    }
}

impl Drop for Sidecar {
    fn drop(&mut self) {
        self.stop();
    }
}

pub fn health_ok(port: u16) -> bool {
    let url = format!("http://127.0.0.1:{port}/health");
    ureq::AgentBuilder::new()
        .timeout(Duration::from_millis(400))
        .build()
        .get(&url)
        .call()
        .map(|r| r.status() < 500)
        .unwrap_or(false)
}

pub fn ensure_dirs(paths: &SidecarPaths) -> Result<(), String> {
    fs::create_dir_all(&paths.bin_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&paths.models_dir).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn download_file(url: &str, dest: &Path, progress: &Arc<Mutex<JobStatus>>, label: &str) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = dest.with_extension("part");
    let response = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(600))
        .user_agent("akemi-painel")
        .build()
        .get(url)
        .call()
        .map_err(|e| e.to_string())?;
    let total = response
        .header("Content-Length")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let mut reader = response.into_reader();
    let mut file = File::create(&tmp).map_err(|e| e.to_string())?;
    let mut buf = [0u8; 64 * 1024];
    let mut done = 0u64;
    loop {
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        done += n as u64;
        *progress.lock().unwrap() = JobStatus::Working {
            label: label.into(),
            done,
            total,
        };
    }
    drop(file);
    fs::rename(&tmp, dest).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn wait_for_health(child: &mut Child, port: u16, tries: u32) -> Result<(), String> {
    for _ in 0..tries {
        if health_ok(port) {
            return Ok(());
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                let mut err = String::new();
                if let Some(mut stderr) = child.stderr.take() {
                    let _ = stderr.read_to_string(&mut err);
                }
                let detail = err.trim();
                return Err(if detail.is_empty() {
                    format!("o motor local saiu antes de ficar pronto ({status})")
                } else {
                    format!("o motor local saiu antes de ficar pronto ({status}): {detail}")
                });
            }
            Ok(None) => {}
            Err(e) => return Err(format!("não consegui acompanhar o motor local: {e}")),
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Err(format!(
        "o motor local não respondeu a tempo em http://127.0.0.1:{port}/health"
    ))
}

pub fn extract_archive(archive: &Path, dest_dir: &Path) -> Result<(), String> {
    let name = archive.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        extract_tar_gz(archive, dest_dir)
    } else {
        extract_zip(archive, dest_dir)
    }
}

fn extract_tar_gz(archive: &Path, dest_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;
    let mut cmd = Command::new("tar");
    cmd.args(["-xzf", &archive.to_string_lossy(), "-C", &dest_dir.to_string_lossy()]);
    hide_window(&mut cmd);
    let out = cmd.output().map_err(|e| format!("não consegui abrir o tar: {e}"))?;
    if !out.status.success() {
        return Err(format!("tar falhou: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    ensure_server_executable(dest_dir);
    Ok(())
}

pub fn extract_zip(zip_path: &Path, dest_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;
    let dest_root = dest_dir.canonicalize().map_err(|e| e.to_string())?;
    let file = File::open(zip_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    archive
        .validate_header_consistency()
        .map_err(|e| format!("zip com cabeçalhos inconsistentes: {e}"))?;
    for i in 0..archive.len() {
        let mut item = archive.by_index(i).map_err(|e| e.to_string())?;
        if item.is_symlink() {
            return Err("zip com symlink não permitido".into());
        }
        let name = item.enclosed_name().ok_or("zip com caminho inválido")?;
        let out = confined_output_path(&dest_root, &name)?;
        reject_symlink_ancestors(&dest_root, &out)?;
        if item.is_dir() {
            fs::create_dir_all(&out).map_err(|e| e.to_string())?;
            ensure_resolved_inside(&dest_root, &out)?;
            continue;
        }
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            ensure_resolved_inside(&dest_root, parent)?;
        }
        reject_existing_symlink(&out)?;
        let mut dest = File::create(&out).map_err(|e| e.to_string())?;
        std::io::copy(&mut item, &mut dest).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Some(mode) = item.unix_mode() {
                // Só bits rwx: SUID/SGID/sticky do zip não entram no disco.
                let safe_mode = mode & 0o777;
                let _ = fs::set_permissions(&out, fs::Permissions::from_mode(safe_mode));
            }
        }
        ensure_executable_if_server(&out);
    }
    ensure_server_executable(dest_dir);
    Ok(())
}

fn confined_output_path(dest_root: &Path, name: &Path) -> Result<PathBuf, String> {
    if name.as_os_str().is_empty()
        || name.is_absolute()
        || name.components().any(|c| {
            matches!(
                c,
                std::path::Component::ParentDir | std::path::Component::RootDir | std::path::Component::Prefix(_)
            )
        })
    {
        return Err("zip com caminho inválido".into());
    }
    let out = dest_root.join(name);
    if !out.starts_with(dest_root) {
        return Err("zip com caminho inválido".into());
    }
    Ok(out)
}

fn reject_existing_symlink(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => Err("zip tentou escrever através de um symlink".into()),
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

fn reject_symlink_ancestors(dest_root: &Path, out: &Path) -> Result<(), String> {
    let relative = out
        .strip_prefix(dest_root)
        .map_err(|_| "zip com caminho inválido".to_string())?;
    let mut current = dest_root.to_path_buf();
    reject_existing_symlink(&current)?;
    for component in relative.components() {
        current.push(component);
        reject_existing_symlink(&current)?;
    }
    Ok(())
}

fn ensure_resolved_inside(dest_root: &Path, path: &Path) -> Result<(), String> {
    let resolved = path.canonicalize().map_err(|e| e.to_string())?;
    if !resolved.starts_with(dest_root) {
        return Err("zip tentou escrever através de um symlink".into());
    }
    Ok(())
}

fn ensure_executable_if_server(path: &Path) {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if name == "llama-server"
        || name.eq_ignore_ascii_case("llama-server.exe")
        || name.ends_with(".so")
        || name.ends_with(".dylib")
    {
        set_executable(path);
    }
}

fn ensure_server_executable(dir: &Path) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                ensure_server_executable(&p);
            } else {
                ensure_executable_if_server(&p);
            }
        }
    }
}

fn set_executable(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o755));
    }
    let _ = path;
}

pub fn latest_llama_tag() -> String {
    let url = "https://api.github.com/repos/ggml-org/llama.cpp/releases/latest";
    ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(15))
        .user_agent("akemi-painel")
        .build()
        .get(url)
        .call()
        .ok()
        .and_then(|r| r.into_json::<serde_json::Value>().ok())
        .and_then(|v| v.get("tag_name")?.as_str().map(|s| s.to_string()))
        .unwrap_or_else(|| "b13731".into())
}

pub fn download_server(
    paths: &SidecarPaths,
    nvidia: bool,
    progress: &Arc<Mutex<JobStatus>>,
) -> Result<PathBuf, String> {
    ensure_dirs(paths)?;
    if let Some(found) = locate_server(paths) {
        return Ok(found);
    }
    *progress.lock().unwrap() = JobStatus::Working {
        label: "baixando o motor local…".into(),
        done: 0,
        total: 0,
    };
    let tag = latest_llama_tag();
    let asset = release_asset_name(current_os(), std::env::consts::ARCH, nvidia, &tag);
    let url = format!("https://github.com/ggml-org/llama.cpp/releases/download/{tag}/{asset}");
    let zip_path = paths.root.join(&asset);
    download_file(&url, &zip_path, progress, "baixando o motor local…")?;
    *progress.lock().unwrap() = JobStatus::Working {
        label: "instalando o motor local…".into(),
        done: 1,
        total: 1,
    };
    extract_archive(&zip_path, &paths.bin_dir)?;
    locate_server(paths).ok_or_else(|| "baixei o pacote, mas não achei o llama-server".into())
}

pub fn download_model(
    paths: &SidecarPaths,
    model: &CatalogModel,
    progress: &Arc<Mutex<JobStatus>>,
) -> Result<PathBuf, String> {
    ensure_dirs(paths)?;
    let dest = paths.model_path(model);
    if dest.is_file() {
        return Ok(dest);
    }
    download_file(
        &download_url(model),
        &dest,
        progress,
        &format!("baixando {}…", model.label),
    )?;
    Ok(dest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hardware::{HardwareInfo, GIB};

    fn hw() -> HardwareInfo {
        HardwareInfo {
            total_ram_bytes: 16 * GIB,
            available_ram_bytes: 10 * GIB,
            cpu_cores: 8,
            free_disk_bytes: 40 * GIB,
            gpu_name: Some("RTX".into()),
            vram_total_bytes: Some(8 * GIB),
            vram_free_bytes: Some(7 * GIB),
        }
    }

    #[test]
    fn paths_live_under_data_llm() {
        let p = SidecarPaths::from_data_dir(Path::new("data"));
        assert!(p.root.ends_with("llm"));
        assert!(p.models_dir.ends_with("models"));
        let name = p.server_bin.file_name().unwrap().to_string_lossy();
        assert!(name.starts_with("llama-server"));
    }

    #[test]
    fn command_uses_localhost_and_openai_port() {
        let paths = SidecarPaths::from_data_dir(Path::new("data"));
        let plan = build_command(&paths, Path::new("data/llm/models/m.gguf"), &hw(), Tier::MidGpu, 8080);
        assert_eq!(plan.base_url(), "http://127.0.0.1:8080/v1");
        assert!(plan.args.windows(2).any(|w| w[0] == "--port" && w[1] == "8080"));
        assert!(plan.args.windows(2).any(|w| w[0] == "--host" && w[1] == "127.0.0.1"));
        assert!(plan.args.windows(2).any(|w| w[0] == "--alias" && w[1] == LOCAL_ALIAS));
        assert!(plan.args.windows(2).any(|w| w[0] == "--n-gpu-layers" && w[1] == "32"));
    }

    #[test]
    fn cpu_tier_disables_gpu_layers() {
        let paths = SidecarPaths::from_data_dir(Path::new("data"));
        let plan = build_command(&paths, Path::new("m.gguf"), &hw(), Tier::CpuOnly, 8080);
        assert!(plan.args.windows(2).any(|w| w[0] == "--n-gpu-layers" && w[1] == "0"));
    }

    #[test]
    fn windows_cuda_asset_when_nvidia() {
        let name = release_asset_name("windows", "x86_64", true, "b1");
        assert!(name.contains("win-cuda"));
        let cpu = release_asset_name("windows", "x86_64", false, "b1");
        assert!(cpu.contains("win-cpu-x64"));
        let linux = release_asset_name("linux", "x86_64", false, "b1");
        assert!(linux.contains("ubuntu"));
        assert!(linux.ends_with(".tar.gz"));
        let mac = release_asset_name("macos", "aarch64", false, "b1");
        assert!(mac.contains("macos"));
        assert!(mac.contains("arm64"));
        assert!(!mac.contains("ubuntu"));
        let mac_intel = release_asset_name("macos", "x86_64", false, "b1");
        assert_eq!(mac_intel, "llama-b1-bin-macos-x64.tar.gz");
    }

    #[test]
    fn sidecar_uses_configured_port() {
        let dir = std::env::temp_dir().join("akemi-sidecar-port");
        let side = Sidecar::with_port(&dir, 8099);
        assert_eq!(side.port, 8099);
        assert_eq!(side.endpoint(), "http://127.0.0.1:8099/v1");
        let plan = build_command(&side.paths, Path::new("m.gguf"), &hw(), Tier::CpuOnly, side.port);
        assert!(plan.args.windows(2).any(|w| w[0] == "--port" && w[1] == "8099"));
        assert_eq!(plan.base_url(), "http://127.0.0.1:8099/v1");
    }

    #[test]
    fn wait_reports_early_exit() {
        let mut child = if cfg!(windows) {
            Command::new("cmd")
                .args(["/C", "exit 7"])
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        } else {
            Command::new("sh")
                .args(["-c", "echo boom >&2; exit 7"])
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        };
        let err = wait_for_health(&mut child, 1, 8).unwrap_err();
        assert!(err.contains("saiu antes"), "{err}");
    }

    #[test]
    fn extract_zip_marks_llama_server_executable() {
        let dir = std::env::temp_dir().join("akemi-zip-exec");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let zip_path = dir.join("pack.zip");
        {
            let file = File::create(&zip_path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default();
            zip.start_file("llama-server", opts).unwrap();
            zip.write_all(b"#!/bin/sh\n").unwrap();
            zip.finish().unwrap();
        }
        let dest = dir.join("out");
        extract_zip(&zip_path, &dest).unwrap();
        let bin = dest.join("llama-server");
        assert!(bin.is_file());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&bin).unwrap().permissions().mode();
            assert_eq!(mode & 0o111, 0o111);
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn extract_zip_rejects_path_traversal() {
        let dir = std::env::temp_dir().join("akemi-zip-slip");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let zip_path = dir.join("slip.zip");
        {
            let file = File::create(&zip_path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default();
            zip.start_file("../escape.txt", opts).unwrap();
            zip.write_all(b"nope").unwrap();
            zip.finish().unwrap();
        }
        let dest = dir.join("out");
        let err = extract_zip(&zip_path, &dest).unwrap_err();
        assert!(err.contains("caminho inválido"), "{err}");
        assert!(!dir.join("escape.txt").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn extract_zip_rejects_symlink_entries() {
        let dir = std::env::temp_dir().join("akemi-zip-symlink");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let zip_path = dir.join("link.zip");
        {
            let file = File::create(&zip_path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default();
            zip.add_symlink("llama-server", "../outside", opts).unwrap();
            zip.finish().unwrap();
        }
        let dest = dir.join("out");
        let err = extract_zip(&zip_path, &dest).unwrap_err();
        assert!(err.contains("symlink"), "{err}");
        assert!(!dest.join("llama-server").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn extract_zip_rejects_symlink_ancestor() {
        let dir = std::env::temp_dir().join("akemi-zip-symlink-ancestor");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let outside = dir.join("outside");
        fs::create_dir_all(&outside).unwrap();
        let dest = dir.join("out");
        fs::create_dir_all(&dest).unwrap();
        let link = dest.join("root");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_dir(&outside, &link).unwrap();
        let zip_path = dir.join("nested.zip");
        {
            let file = File::create(&zip_path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default();
            zip.start_file("root/sub/file.txt", opts).unwrap();
            zip.write_all(b"escaped").unwrap();
            zip.finish().unwrap();
        }
        let err = extract_zip(&zip_path, &dest).unwrap_err();
        assert!(err.contains("symlink"), "{err}");
        assert!(!outside.join("sub").join("file.txt").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn start_without_binary_fails_cleanly() {
        let dir = std::env::temp_dir().join("akemi-sidecar-test-missing");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let mut side = Sidecar::new(&dir);
        let err = side.start(Path::new("nope.gguf"), &hw(), Tier::CpuOnly).unwrap_err();
        assert!(err.contains("motor local") || err.contains("modelo"));
        side.stop();
        let _ = fs::remove_dir_all(&dir);
    }
}
