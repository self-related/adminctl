fn main() {
    let mut args = std::env::args().skip(1); // skip arg0 with program path
    let cmd_name = "systemctl";

    let mode = match args.next() {
        Some(arg1) => {
            if ["start", "stop", "restart"].contains(&arg1.to_lowercase().as_str()) {
                arg1
            } else {
                panic!("unknown mode: {}", arg1);
            }
        }
        None => panic!("1st arg not provided"),
    };

    let service_name = args.next().expect("2nd argument provided - service name");

    let mut cmd = std::process::Command::new(cmd_name);
    cmd.arg(&mode).arg(&service_name);

    println!("executing: {cmd_name} {mode} {service_name}");
    _ = cmd.spawn();
}
