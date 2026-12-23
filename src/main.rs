use std::ffi::c_uint;
use std::fs;
use std::io::ErrorKind;
use std::process::{Command, ExitCode, Stdio};

unsafe extern "C" {
    fn geteuid() -> c_uint;
}

fn run(program: &str, args: &[&str]) -> Result<(), String> {
    let status = Command::new(program)
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|error| format!("could not start {program}: {error}"))?;
    println!("{}, {}", program, args.concat());
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program} failed ({status})"))
    }
}

fn bootstrap() -> Result<(), String> {
    // geteuid takes no arguments and has no caller-side safety requirements.
    if unsafe { geteuid() } != 0 {
        return Err("run this program as root on the Arch Linux live ISO".into());
    }

     const EFI_PLATFORM_SIZE: &str = "/sys/firmware/efi/fw_platform_size";
    match fs::read_to_string(EFI_PLATFORM_SIZE) {
        Ok(size) if matches!(size.trim(), "32" | "64") => {}
        Ok(size) => {
            return Err(format!("unexpected EFI firmware platform size: {:?}", size.trim()));
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Err("UEFI boot required. Reboot the Arch Linux live ISO in UEFI mode.".into());
        }
        Err(error) => return Err(format!("could not verify UEFI boot: {EFI_PLATFORM_SIZE}: {error}")),
    }

    run(
        "/usr/bin/mount",
        &["-o ", "remount,size=2G ", "/run/archiso/cowspace"],
    )?;
    run("/usr/bin/pacman", &["-Syu", "base-devel"])
}

fn main() -> ExitCode {
    match bootstrap() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("archiso-bootstrap: {error}");
            ExitCode::FAILURE
        }
    }
}
