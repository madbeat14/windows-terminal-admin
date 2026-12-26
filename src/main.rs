#![cfg_attr(not(test), windows_subsystem = "windows")]

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const TASK_NAME: &str = "WindowsTerminalAdmin";

const TASK_XML_TEMPLATE: &str = r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.4" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Author>{AUTHOR}</Author>
    <Description>Launch Windows Terminal on demand with Highest privileges</Description>
    <URI>\WindowsTerminalAdmin</URI>
  </RegistrationInfo>
  <Triggers />
  <Principals>
    <Principal id="Author">
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>Parallel</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>false</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>
    <IdleSettings>
      <StopOnIdleEnd>false</StopOnIdleEnd>
      <RestartOnIdle>false</RestartOnIdle>
    </IdleSettings>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>false</Hidden>
    <RunOnlyIfIdle>false</RunOnlyIfIdle>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>4</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{WT_EXE}</Command>
      <WorkingDirectory>{WORK_DIR}</WorkingDirectory>
    </Exec>
  </Actions>
</Task>"#;

#[derive(Debug, PartialEq, Eq)]
enum Action {
    Launch,
    InstallTask,
    UninstallTask,
    Status,
}

fn parse_action<I, S>(args: I) -> Result<Action, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut iter = args.into_iter();
    let _bin = iter.next();
    match iter.next().as_ref().map(|s| s.as_ref()) {
        None => Ok(Action::Launch),
        Some("--install-task") => Ok(Action::InstallTask),
        Some("--uninstall-task") => Ok(Action::UninstallTask),
        Some("--status") => Ok(Action::Status),
        Some(other) => Err(format!("Unknown argument: {other}")),
    }
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn render_task_xml(author: &str, wt_exe: &str, work_dir: &str) -> String {
    TASK_XML_TEMPLATE
        .replace("{AUTHOR}", &xml_escape(author))
        .replace("{WT_EXE}", &xml_escape(wt_exe))
        .replace("{WORK_DIR}", &xml_escape(work_dir))
}

fn system32_exe(name: &str) -> PathBuf {
    if let Ok(sys_root) = env::var("SystemRoot") {
        PathBuf::from(sys_root).join("System32").join(name)
    } else {
        PathBuf::from(r"C:\Windows\System32").join(name)
    }
}

fn run_schtasks(args: &[&str]) -> Result<(), String> {
    let mut cmd = Command::new(system32_exe("schtasks.exe"));
    cmd.args(args);
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let output = cmd
        .output()
        .map_err(|e| format!("Failed to invoke schtasks.exe: {e}"))?;

    if output.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        Err(format!(
            "schtasks.exe failed (code {:?}): {} {}",
            output.status.code(),
            stderr.trim(),
            stdout.trim()
        ))
    }
}

fn launch_terminal() -> Result<(), String> {
    run_schtasks(&["/Run", "/TN", TASK_NAME])
}

fn install_task() -> Result<(), String> {
    let author = env::var("USERNAME").unwrap_or_else(|_| "User".to_string());
    let local_app_data = env::var("LOCALAPPDATA")
        .map_err(|_| "LOCALAPPDATA environment variable is not set".to_string())?;
    let work_dir = env::var("USERPROFILE").unwrap_or_else(|_| r"C:\".to_string());
    let wt_exe = PathBuf::from(local_app_data)
        .join("Microsoft")
        .join("WindowsApps")
        .join("wt.exe");

    let xml_content = render_task_xml(&author, &wt_exe.to_string_lossy(), &work_dir);

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let temp_xml = env::temp_dir().join(format!("wt_admin_task_{nanos}.xml"));

    // Write UTF-16 LE with BOM (required by schtasks /Create /XML)
    let mut utf16_bom: Vec<u8> = Vec::with_capacity(2 + xml_content.len() * 2);
    utf16_bom.push(0xFF);
    utf16_bom.push(0xFE);
    for unit in xml_content.encode_utf16() {
        utf16_bom.push((unit & 0xFF) as u8);
        utf16_bom.push((unit >> 8) as u8);
    }

    fs::write(&temp_xml, utf16_bom)
        .map_err(|e| format!("Failed to write temporary task XML: {e}"))?;

    let xml_path_str = temp_xml.to_string_lossy().to_string();
    let result = run_schtasks(&["/Create", "/TN", TASK_NAME, "/XML", &xml_path_str, "/F"]);
    let _ = fs::remove_file(&temp_xml);
    result
}

fn uninstall_task() -> Result<(), String> {
    run_schtasks(&["/Delete", "/TN", TASK_NAME, "/F"])
}

fn query_task() -> Result<(), String> {
    run_schtasks(&["/Query", "/TN", TASK_NAME])
}

fn main() -> ExitCode {
    let action = match parse_action(env::args()) {
        Ok(a) => a,
        Err(_) => return ExitCode::from(2),
    };

    let result = match action {
        Action::Launch => launch_terminal(),
        Action::InstallTask => install_task(),
        Action::UninstallTask => uninstall_task(),
        Action::Status => query_task(),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_action() {
        assert_eq!(parse_action(["wt-admin.exe"]).unwrap(), Action::Launch);
        assert_eq!(
            parse_action(["wt-admin.exe", "--install-task"]).unwrap(),
            Action::InstallTask
        );
        assert_eq!(
            parse_action(["wt-admin.exe", "--uninstall-task"]).unwrap(),
            Action::UninstallTask
        );
        assert_eq!(
            parse_action(["wt-admin.exe", "--status"]).unwrap(),
            Action::Status
        );
        assert!(parse_action(["wt-admin.exe", "--unknown"]).is_err());
    }

    #[test]
    fn test_xml_escape() {
        assert_eq!(xml_escape("A & B <C> \"D\" 'E'"), "A &amp; B &lt;C&gt; &quot;D&quot; &apos;E&apos;");
    }

    #[test]
    fn test_render_task_xml() {
        let xml = render_task_xml(
            "papop",
            r"C:\Users\papop\AppData\Local\Microsoft\WindowsApps\wt.exe",
            r"C:\Users\papop",
        );
        assert!(xml.contains("<Author>papop</Author>"));
        assert!(xml.contains("<RunLevel>HighestAvailable</RunLevel>"));
        assert!(xml.contains("<MultipleInstancesPolicy>Parallel</MultipleInstancesPolicy>"));
        assert!(xml.contains("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
        assert!(xml.contains(r"<Command>C:\Users\papop\AppData\Local\Microsoft\WindowsApps\wt.exe</Command>"));
        assert!(xml.contains(r"<WorkingDirectory>C:\Users\papop</WorkingDirectory>"));
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn test_system32_exe_path() {
        let path = system32_exe("schtasks.exe");
        let lower = path.to_string_lossy().to_lowercase();
        assert!(lower.contains("system32"));
        assert!(lower.ends_with("schtasks.exe"));
    }
}
