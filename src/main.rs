fn main() {
    let mut args = std::env::args().skip(1); // skip arg0 with program path
    let cmd_name = "systemctl";

    let arg1 = args.next().expect("arg1 should be provided").to_lowercase();

    let mode = if arg1 == "start" || arg1 == "stop" || arg1 == "restart" {
        arg1
    } else {
        panic!("unknown mode: {arg1}");
    };

    let service_name = args.next().expect("2nd argument provided - service name");

    let mut cmd = std::process::Command::new(cmd_name);
    cmd.arg(&mode).arg(&service_name);

    println!("executing: {cmd_name} {mode} {service_name}");
    _ = cmd.spawn();
}
