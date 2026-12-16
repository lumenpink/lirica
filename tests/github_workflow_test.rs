//! Contrato do espelho de checks no GitHub (ticket #81, onda 2 da CI
//! externa) — ver `docs/dev/ci-e-espelho-github.md`.
//!
//! Trava a equivalência entre o workflow canônico
//! (`.forgejo/workflows/ci.yaml`) e o espelho
//! (`.github/workflows/ci.yml`): o espelho contém só os checks, na
//! imagem hermética vinda do GHCR, com a guarda de `server_url`, sem
//! segredos e sem nenhum passo de publicação.

use std::fs;

fn canonico() -> String {
    fs::read_to_string(".forgejo/workflows/ci.yaml")
        .expect(".forgejo/workflows/ci.yaml deve existir")
}

fn espelho() -> String {
    fs::read_to_string(".github/workflows/ci.yml")
        .expect(".github/workflows/ci.yml deve existir (espelho de checks do ticket #81)")
}

#[test]
fn espelho_usa_imagem_hermetica_do_ghcr() {
    let espelho = espelho();
    assert!(
        espelho.contains("ghcr.io/lumenpink/gost-ci-wasm:latest"),
        "espelho deve usar a imagem gost-ci-wasm do GHCR"
    );
    assert!(
        !espelho.contains("gambi.2lp.in/lumen/gost-ci-wasm"),
        "espelho não deve apontar pro registro local da Gambi"
    );
}

#[test]
fn canonico_usa_imagem_hermetica_do_ghcr() {
    let canonico = canonico();
    assert!(
        canonico.contains("ghcr.io/lumenpink/gost-ci-wasm:latest"),
        "workflow canônico deve ler a imagem gost-ci-wasm do GHCR"
    );
    assert!(
        !canonico.contains("gambi.2lp.in/lumen/gost-ci-wasm"),
        "workflow canônico não deve apontar pro registro local da Gambi"
    );
}

#[test]
fn espelho_tem_guarda_de_server_url() {
    assert!(
        espelho().contains("if: github.server_url == 'https://github.com'"),
        "job do espelho precisa da guarda contra o fallback da Forgejo"
    );
}

#[test]
fn espelho_registra_safe_directory_pro_git_do_conteiner() {
    assert!(
        espelho().contains("git config --global --add safe.directory \"$GITHUB_WORKSPACE\""),
        "job em contêiner precisa registrar o safe.directory após o checkout"
    );
}

#[test]
fn espelho_contem_so_os_checks_do_canonico() {
    let espelho = espelho();
    for comando in [
        "rustc --version",
        "node --test tests/drafts.test.mjs tests/verse_sync.test.mjs",
        "cargo test --all-targets",
        "cargo fmt --check",
        "cargo clippy --all-targets -- -D warnings",
        "wasm-pack build --target web --out-dir site/pkg --release",
    ] {
        assert!(espelho.contains(comando), "espelho sem o check: {comando}");
    }
}

#[test]
fn espelho_nao_publica_nem_usa_segredos() {
    let espelho = espelho();
    assert!(
        !espelho.contains("cccp package upload"),
        "publish é exclusivo do workflow canônico"
    );
    assert!(
        !espelho.contains("secrets."),
        "espelho não pode referenciar segredos"
    );
    assert!(
        !espelho.contains("GAMBI_2LP_IN_TOKEN"),
        "token interno da fábrica não mora no espelho"
    );
    assert!(
        canonico().contains("cccp package upload site"),
        "o publish continua no workflow canônico"
    );
}

#[test]
fn espelho_nao_traz_o_par_de_no_proxy_que_o_github_rejeita() {
    let espelho = espelho();
    assert!(
        !(espelho.contains("no_proxy") && espelho.contains("NO_PROXY")),
        "no_proxy e NO_PROXY juntos no mesmo env invalidam o workflow no GitHub"
    );
}
