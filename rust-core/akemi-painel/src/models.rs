//! Descoberta de modelos GGUF: Hugging Face quando há rede, lista curada
//! quando está offline ou a API recusa. A conta de "cabe neste PC" fica aqui.

use std::time::Duration;

use crate::hardware::{classify, HardwareInfo, Tier, GIB};

/// Um modelo quantizado que a Akemi sabe baixar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogModel {
    pub id: String,
    pub repo: String,
    pub filename: String,
    pub label: String,
    pub params_b: u32, // décimos de bilhão: 15 = 1.5B
    pub size_bytes: u64,
    pub quant: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    Comfortable,
    Tight,
    TooBig,
}

impl Fit {
    pub fn label_pt(self) -> &'static str {
        match self {
            Fit::Comfortable => "cabe folgado",
            Fit::Tight => "cabe justo",
            Fit::TooBig => "não cabe bem neste PC",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recommendation {
    pub model: CatalogModel,
    pub fit: Fit,
    pub recommended: bool,
    pub reason_pt: String,
}

/// Lista curada, usada offline e para completar a busca online.
pub fn fallback_catalog() -> Vec<CatalogModel> {
    vec![
        model(
            "qwen2.5-1.5b-q4",
            "Qwen/Qwen2.5-1.5B-Instruct-GGUF",
            "qwen2.5-1.5b-instruct-q4_k_m.gguf",
            "Qwen 2.5 1.5B (leve)",
            15,
            1_100_000_000,
            "Q4_K_M",
        ),
        model(
            "llama3.2-3b-q4",
            "bartowski/Llama-3.2-3B-Instruct-GGUF",
            "Llama-3.2-3B-Instruct-Q4_K_M.gguf",
            "Llama 3.2 3B",
            30,
            2_000_000_000,
            "Q4_K_M",
        ),
        model(
            "qwen2.5-3b-q4",
            "Qwen/Qwen2.5-3B-Instruct-GGUF",
            "qwen2.5-3b-instruct-q4_k_m.gguf",
            "Qwen 2.5 3B",
            30,
            2_000_000_000,
            "Q4_K_M",
        ),
        model(
            "phi-3.5-mini-q4",
            "bartowski/Phi-3.5-mini-instruct-GGUF",
            "Phi-3.5-mini-instruct-Q4_K_M.gguf",
            "Phi 3.5 Mini",
            38,
            2_400_000_000,
            "Q4_K_M",
        ),
        model(
            "qwen2.5-7b-q4",
            "Qwen/Qwen2.5-7B-Instruct-GGUF",
            "qwen2.5-7b-instruct-q4_k_m.gguf",
            "Qwen 2.5 7B",
            70,
            4_700_000_000,
            "Q4_K_M",
        ),
        model(
            "llama3.1-8b-q4",
            "bartowski/Meta-Llama-3.1-8B-Instruct-GGUF",
            "Meta-Llama-3.1-8B-Instruct-Q4_K_M.gguf",
            "Llama 3.1 8B",
            80,
            4_900_000_000,
            "Q4_K_M",
        ),
        model(
            "qwen2.5-14b-q4",
            "Qwen/Qwen2.5-14B-Instruct-GGUF",
            "qwen2.5-14b-instruct-q4_k_m.gguf",
            "Qwen 2.5 14B",
            140,
            9_000_000_000,
            "Q4_K_M",
        ),
    ]
}

fn model(
    id: &str,
    repo: &str,
    filename: &str,
    label: &str,
    params_b: u32,
    size_bytes: u64,
    quant: &str,
) -> CatalogModel {
    CatalogModel {
        id: id.into(),
        repo: repo.into(),
        filename: filename.into(),
        label: label.into(),
        params_b,
        size_bytes,
        quant: quant.into(),
    }
}

/// Memória aproximada para rodar o arquivo: pesos + folga de contexto.
pub fn estimated_runtime_bytes(file_size: u64) -> u64 {
    file_size + file_size / 5 + 800 * crate::hardware::MIB
}

/// Orçamento de memória que o modelo pode usar neste PC.
pub fn memory_budget(hw: &HardwareInfo, tier: Tier) -> u64 {
    match tier {
        Tier::CloudRecommended => hw.available_ram_bytes * 45 / 100,
        Tier::CpuOnly => hw.available_ram_bytes * 70 / 100,
        Tier::MidGpu | Tier::StrongGpu => {
            let vram = hw.vram_bytes();
            let gpu = vram * 85 / 100;
            gpu.max(hw.available_ram_bytes * 40 / 100)
        }
    }
}

pub fn fit_for(model: &CatalogModel, hw: &HardwareInfo, tier: Tier) -> Fit {
    if model.size_bytes + GIB > hw.free_disk_bytes && hw.free_disk_bytes > 0 {
        return Fit::TooBig;
    }
    let need = estimated_runtime_bytes(model.size_bytes);
    let budget = memory_budget(hw, tier);
    if budget == 0 {
        return Fit::TooBig;
    }
    if need + GIB / 2 <= budget {
        Fit::Comfortable
    } else if need <= budget + budget / 5 {
        Fit::Tight
    } else {
        Fit::TooBig
    }
}

pub fn recommend(hw: &HardwareInfo, catalog: &[CatalogModel]) -> Vec<Recommendation> {
    let tier = classify(hw);
    let mut out: Vec<Recommendation> = catalog
        .iter()
        .cloned()
        .map(|model| {
            let fit = fit_for(&model, hw, tier);
            Recommendation {
                reason_pt: reason_for(tier, fit, &model),
                model,
                fit,
                recommended: false,
            }
        })
        .collect();
    // O recomendado é o maior que cabe folgado; se nenhum, o maior justo.
    if let Some(idx) = best_index(&out, Fit::Comfortable).or_else(|| best_index(&out, Fit::Tight)) {
        out[idx].recommended = true;
        if tier != Tier::CloudRecommended {
            out[idx].reason_pt = format!("Recomendado para seu PC. {}", out[idx].reason_pt);
        }
    }
    if tier == Tier::CloudRecommended {
        for rec in &mut out {
            if !rec.reason_pt.contains("nuvem") {
                rec.reason_pt = format!(
                    "{} A nuvem (NVIDIA NIM) costuma responder mais rápido neste PC.",
                    rec.reason_pt
                );
            }
        }
    }
    out.sort_by(|a, b| {
        b.recommended
            .cmp(&a.recommended)
            .then(fit_rank(a.fit).cmp(&fit_rank(b.fit)))
            .then(b.model.params_b.cmp(&a.model.params_b))
    });
    out
}

fn fit_rank(fit: Fit) -> u8 {
    match fit {
        Fit::Comfortable => 0,
        Fit::Tight => 1,
        Fit::TooBig => 2,
    }
}

fn best_index(recs: &[Recommendation], want: Fit) -> Option<usize> {
    recs.iter()
        .enumerate()
        .filter(|(_, r)| r.fit == want)
        .max_by_key(|(_, r)| r.model.params_b)
        .map(|(i, _)| i)
}

fn reason_for(tier: Tier, fit: Fit, model: &CatalogModel) -> String {
    let size = crate::hardware::fmt_gb(model.size_bytes);
    match (tier, fit) {
        (_, Fit::TooBig) => format!("{size} · {}", fit.label_pt()),
        (Tier::CloudRecommended, _) => {
            format!(
                "{size} · {} · prefira a nuvem se quiser resposta rápida",
                fit.label_pt()
            )
        }
        _ => format!("{size} · {}", fit.label_pt()),
    }
}

pub fn download_url(model: &CatalogModel) -> String {
    format!("https://huggingface.co/{}/resolve/main/{}", model.repo, model.filename)
}

/// Busca no Hugging Face; se falhar, devolve a lista curada.
pub fn discover(hw: &HardwareInfo) -> (Vec<Recommendation>, bool) {
    match fetch_huggingface() {
        Ok(online) if !online.is_empty() => {
            let online = resolve_repo_files(online, classify(hw));
            let mut catalog = fallback_catalog();
            for item in online {
                if item.filename.is_empty() {
                    continue;
                }
                if !catalog
                    .iter()
                    .any(|c| c.repo == item.repo && c.filename == item.filename)
                {
                    catalog.push(item);
                }
            }
            let fitted: Vec<CatalogModel> = compatible(&catalog, hw).into_iter().cloned().collect();
            let use_list = if fitted.is_empty() { catalog } else { fitted };
            (recommend(hw, &use_list), true)
        }
        _ => {
            let catalog = fallback_catalog();
            let fitted: Vec<CatalogModel> = compatible(&catalog, hw).into_iter().cloned().collect();
            let use_list = if fitted.is_empty() { catalog } else { fitted };
            (recommend(hw, &use_list), false)
        }
    }
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(6))
        .timeout(Duration::from_secs(20))
        .user_agent("akemi-painel")
        .build()
}

fn fetch_huggingface() -> Result<Vec<CatalogModel>, String> {
    let url = "https://huggingface.co/api/models?filter=gguf&pipeline_tag=text-generation&sort=downloads&direction=-1&limit=25";
    let response = agent().get(url).call().map_err(|e| e.to_string())?;
    let value: serde_json::Value = response.into_json().map_err(|e| e.to_string())?;
    parse_hf_list(&value)
}

/// Interpreta a lista `/api/models`. Público para testes.
pub fn parse_hf_list(value: &serde_json::Value) -> Result<Vec<CatalogModel>, String> {
    let arr = value.as_array().ok_or("resposta do Hugging Face não é lista")?;
    let mut out = Vec::new();
    for item in arr {
        if item.get("gated").and_then(|v| v.as_bool()) == Some(true) {
            continue;
        }
        let repo = item.get("id").and_then(|v| v.as_str()).unwrap_or("");
        if repo.is_empty() {
            continue;
        }
        let params_b = guess_params_b(repo);
        if params_b == 0 || params_b > 140 {
            continue;
        }
        let size = item
            .pointer("/gguf/totalFileSize")
            .and_then(|v| v.as_u64())
            .unwrap_or_else(|| estimate_q4_size(params_b));
        // O nome do arquivo só entra depois de ler a árvore do repositório.
        out.push(CatalogModel {
            id: repo.replace('/', "-").to_lowercase(),
            repo: repo.to_string(),
            filename: String::new(),
            label: repo.rsplit('/').next().unwrap_or(repo).to_string(),
            params_b,
            size_bytes: size,
            quant: String::new(),
        });
    }
    Ok(out)
}

pub fn guess_params_b(name: &str) -> u32 {
    let lower = name.to_lowercase();
    for (pat, val) in [
        ("1.5b", 15),
        ("1.7b", 17),
        ("3.8b", 38),
        ("3b", 30),
        ("7b", 70),
        ("8b", 80),
        ("9b", 90),
        ("14b", 140),
        ("0.5b", 5),
        ("1b", 10),
    ] {
        if lower.contains(pat) {
            return val;
        }
    }
    0
}

pub fn estimate_q4_size(params_b: u32) -> u64 {
    // ~0.6 byte por parâmetro em Q4, params_b em décimos de bilhão.
    (params_b as u64) * 60_000_000
}

/// Arquivos `.gguf` da árvore `/api/models/{repo}/tree/main`.
pub fn parse_tree_ggufs(value: &serde_json::Value) -> Vec<(String, u64)> {
    let Some(arr) = value.as_array() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in arr {
        let kind = item.get("type").and_then(|v| v.as_str()).unwrap_or("file");
        if kind != "file" {
            continue;
        }
        let path = item.get("path").and_then(|v| v.as_str()).unwrap_or("");
        let name = path.rsplit('/').next().unwrap_or(path);
        let lower = name.to_lowercase();
        if !lower.ends_with(".gguf") || lower.contains("mmproj") || lower.contains("imatrix") {
            continue;
        }
        let size = item.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
        out.push((name.to_string(), size));
    }
    out
}

fn quant_of(filename: &str) -> String {
    let upper = filename.to_uppercase();
    for q in [
        "Q8_0", "Q6_K", "Q5_K_M", "Q5_K_S", "Q5_0", "Q4_K_M", "Q4_K_S", "Q4_0", "IQ4_XS", "Q3_K_M", "Q2_K",
    ] {
        if upper.contains(q) {
            return q.to_string();
        }
    }
    "GGUF".into()
}

fn quant_preference(tier: Tier) -> &'static [&'static str] {
    match tier {
        Tier::StrongGpu => &["Q5_K_M", "Q6_K", "Q4_K_M", "Q5_K_S", "Q8_0", "Q4_K_S"],
        Tier::MidGpu => &["Q4_K_M", "Q5_K_M", "Q4_K_S", "Q5_K_S", "Q4_0"],
        Tier::CpuOnly | Tier::CloudRecommended => &["Q4_K_M", "Q4_K_S", "Q4_0", "IQ4_XS", "Q3_K_M"],
    }
}

/// Escolhe um `.gguf` que existe no repositório, na quantização adequada ao PC.
pub fn pick_gguf_file(files: &[(String, u64)], tier: Tier) -> Option<(String, u64, String)> {
    if files.is_empty() {
        return None;
    }
    for want in quant_preference(tier) {
        if let Some((name, size)) = files.iter().find(|(n, _)| n.to_uppercase().contains(want)) {
            return Some((name.clone(), *size, (*want).to_string()));
        }
    }
    let (name, size) = files.iter().min_by_key(|(_, size)| *size)?;
    Some((name.clone(), *size, quant_of(name)))
}

fn fetch_repo_tree(repo: &str) -> Result<Vec<(String, u64)>, String> {
    let url = format!("https://huggingface.co/api/models/{repo}/tree/main");
    let response = agent().get(&url).call().map_err(|e| e.to_string())?;
    let value: serde_json::Value = response.into_json().map_err(|e| e.to_string())?;
    Ok(parse_tree_ggufs(&value))
}

/// Completa cada repositório com um arquivo real. Sem arquivo, o modelo sai da lista.
pub fn resolve_repo_files(models: Vec<CatalogModel>, tier: Tier) -> Vec<CatalogModel> {
    let mut out = Vec::new();
    for mut model in models {
        if !model.filename.is_empty() {
            out.push(model);
            continue;
        }
        let Ok(files) = fetch_repo_tree(&model.repo) else {
            continue;
        };
        let Some((filename, size, quant)) = pick_gguf_file(&files, tier) else {
            continue;
        };
        model.filename = filename;
        if size > 0 {
            model.size_bytes = size;
        }
        model.quant = quant;
        out.push(model);
    }
    out
}

/// Filtra o catálogo pelo orçamento. Público para testes.
pub fn compatible<'a>(catalog: &'a [CatalogModel], hw: &HardwareInfo) -> Vec<&'a CatalogModel> {
    let tier = classify(hw);
    catalog.iter().filter(|m| fit_for(m, hw, tier) != Fit::TooBig).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hardware::HardwareInfo;

    fn hw(ram: u64, avail: u64, disk: u64, vram: Option<u64>) -> HardwareInfo {
        HardwareInfo {
            total_ram_bytes: ram * GIB,
            available_ram_bytes: avail * GIB,
            cpu_cores: 8,
            free_disk_bytes: disk * GIB,
            gpu_name: vram.map(|_| "GPU".into()),
            vram_total_bytes: vram.map(|g| g * GIB),
            vram_free_bytes: vram.map(|g| g * GIB),
        }
    }

    #[test]
    fn fallback_catalog_has_small_and_medium_models() {
        let cat = fallback_catalog();
        assert!(cat.iter().any(|m| m.params_b <= 15));
        assert!(cat.iter().any(|m| m.params_b >= 70));
        assert!(cat.iter().all(|m| m.filename.ends_with(".gguf")));
    }

    #[test]
    fn weak_pc_only_small_models_fit() {
        let hw = hw(8, 5, 20, None);
        let cat = fallback_catalog();
        let ok = compatible(&cat, &hw);
        assert!(ok.iter().all(|m| m.params_b <= 40));
        assert!(!ok.iter().any(|m| m.params_b >= 70));
    }

    #[test]
    fn strong_gpu_fits_7b() {
        let hw = hw(32, 20, 80, Some(12));
        let recs = recommend(&hw, &fallback_catalog());
        let rec = recs.iter().find(|r| r.recommended).unwrap();
        assert!(rec.model.params_b >= 70);
        assert_ne!(rec.fit, Fit::TooBig);
        assert!(rec.reason_pt.contains("Recomendado para seu PC"));
    }

    #[test]
    fn cloud_tier_still_suggests_nim() {
        let hw = hw(4, 2, 20, None);
        let recs = recommend(&hw, &fallback_catalog());
        assert!(recs
            .iter()
            .any(|r| r.reason_pt.to_lowercase().contains("nuvem") || r.reason_pt.contains("NIM")));
    }

    #[test]
    fn runtime_grows_with_file_size() {
        assert!(estimated_runtime_bytes(4 * GIB) > 4 * GIB);
        let small = fallback_catalog()[0].clone();
        let big = fallback_catalog().last().unwrap().clone();
        let pc = hw(16, 10, 40, None);
        let tier = classify(&pc);
        assert_ne!(fit_for(&small, &pc, tier), Fit::TooBig);
        assert_eq!(fit_for(&big, &hw(8, 4, 10, None), Tier::CpuOnly), Fit::TooBig);
    }

    #[test]
    fn parse_hf_skips_gated_and_reads_id() {
        let json = serde_json::json!([
            {"id": "Qwen/Qwen2.5-7B-Instruct-GGUF", "gated": false, "gguf": {"totalFileSize": 4700000000u64}},
            {"id": "secret/Lab-7B-GGUF", "gated": true},
            {"id": "org/Weird-GGUF"}
        ]);
        let parsed = parse_hf_list(&json).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].repo, "Qwen/Qwen2.5-7B-Instruct-GGUF");
        assert_eq!(parsed[0].size_bytes, 4_700_000_000);
        assert_eq!(guess_params_b("foo-1.5b-bar"), 15);
        assert!(parsed[0].filename.is_empty());
    }

    #[test]
    fn pick_gguf_uses_real_filename_and_tier_quant() {
        let tree = serde_json::json!([
            {"type": "file", "path": "readme.md", "size": 10},
            {"type": "file", "path": "model-q8_0.gguf", "size": 8_000_000_000u64},
            {"type": "file", "path": "weird-name-Q4_K_M.gguf", "size": 4_100_000_000u64},
            {"type": "file", "path": "model-Q5_K_M.gguf", "size": 5_200_000_000u64},
            {"type": "file", "path": "mmproj-f16.gguf", "size": 100}
        ]);
        let files = parse_tree_ggufs(&tree);
        assert_eq!(files.len(), 3);
        let cpu = pick_gguf_file(&files, Tier::CpuOnly).unwrap();
        assert_eq!(cpu.0, "weird-name-Q4_K_M.gguf");
        assert_eq!(cpu.2, "Q4_K_M");
        let strong = pick_gguf_file(&files, Tier::StrongGpu).unwrap();
        assert_eq!(strong.0, "model-Q5_K_M.gguf");
        assert!(pick_gguf_file(&[], Tier::CpuOnly).is_none());
    }

    #[test]
    fn download_url_points_to_huggingface() {
        let m = &fallback_catalog()[0];
        let url = download_url(m);
        assert!(url.starts_with("https://huggingface.co/"));
        assert!(url.ends_with(".gguf"));
    }
}
