use std::env;
use std::error::Error;
use std::path::PathBuf;

use codex_exec_server::CODEX_FS_HELPER_ARG1;
use codex_exec_server::ExecServerRuntimePaths;

#[cfg(target_os = "linux")]
use codex_sandboxing::landlock::CODEX_LINUX_SANDBOX_ARG0;
#[cfg(target_os = "linux")]
use std::path::Path;

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    #[cfg(target_os = "linux")]
    let argv0 = env::args_os().next().unwrap_or_default();
    #[cfg(target_os = "linux")]
    if Path::new(&argv0).file_name().and_then(|name| name.to_str())
        == Some(CODEX_LINUX_SANDBOX_ARG0)
    {
        codex_linux_sandbox::run_main();
    }

    let mut args = env::args();
    let _program = args.next();
    let Some(command) = args.next() else {
        return Err("expected command".into());
    };

    match command.as_str() {
        CODEX_FS_HELPER_ARG1 => {
            if args.next().is_some() {
                return Err("fs helper does not accept additional arguments".into());
            }
            codex_exec_server::run_fs_helper_main();
        }
        "exec-server" => {
            let Some(flag) = args.next() else {
                return Err("expected --listen".into());
            };
            if flag != "--listen" {
                return Err(format!("expected --listen, got `{flag}`").into());
            }
            let Some(listen_url) = args.next() else {
                return Err("expected listen URL".into());
            };
            if args.next().is_some() {
                return Err("unexpected extra arguments".into());
            }

            let current_exe = env::current_exe()?;
            let runtime_paths =
                ExecServerRuntimePaths::new(current_exe.clone(), linux_sandbox_exe(&current_exe))?;
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()?;
            runtime.block_on(codex_exec_server::run_main(&listen_url, runtime_paths))?;
            Ok(())
        }
        other => Err(format!("unsupported command `{other}`").into()),
    }
}

fn linux_sandbox_exe(current_exe: &std::path::Path) -> Option<PathBuf> {
    #[cfg(target_os = "linux")]
    {
        Some(current_exe.to_path_buf())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = current_exe;
        None
    }
}
