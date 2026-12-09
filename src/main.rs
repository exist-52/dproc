use std::fs::{File, read_dir};
use std::io::BufReader;
use std::io::Error;
use std::io::prelude::*;
use std::path::PathBuf;

struct Process {
    pid: i32,
    name: String,
}
impl Process {
    fn build(pid: i32, name: String) -> Process {
        Process { pid, name }
    }
}
fn main() {
    let processes = if let Ok(procs) = proc_list() {
        procs
    } else {
        panic!("couldnt read the processes");
    };
    output(processes);
}
fn output(processes: Vec<Process>) {
    for proc in processes {
        println!("|-------------------------------------------------|");
        println!("process_id: {}", proc.pid);
        println!("{}", proc.name);
    }
}
fn proc_list() -> Result<Vec<Process>, Error> {
    let mut processes: Vec<Process> = Vec::new();
    let folders = read_dir("/proc/")?; //yeah this is really practical
    for dir in folders {
        match dir {
            Ok(dir) => {
                let name = dir.file_name().into_string().unwrap();
                match name.parse::<i32>() {
                    Ok(pid) => {
                        let mut path = dir.path();
                        path.push("status");
                        let p_name = read_name(path).unwrap();
                        let proc = Process::build(pid, p_name);

                        processes.push(proc)
                    }
                    Err(_err) => {
                        continue;
                    }
                }
            }
            Err(error) => {
                panic!("fuh: {error}")
            }
        };
    }

    Ok(processes)
}

fn read_name(path: PathBuf) -> Result<String, Error> {
    let pname = match File::open(path) {
        Ok(file) => {
            let mut bufreader = BufReader::new(file);
            let mut line = String::new(); //LA DONNE LUS EST STOCKE DANS LINE IM SO DUMB
            loop {
                line.clear();
                match bufreader.read_line(&mut line) {
                    Ok(_bytes_read) => {
                        if line.contains("Name") {
                            let return_s: &String = &line;
                            break return_s.to_owned();
                        } else {
                            break "coulnd read name".to_owned();
                        }
                    }

                    Err(_err) => continue,
                };
            }
        }
        Err(_err) => {
            panic!("COULDNT OPEN IT: {_err}"); //i tried returning the error, it said the arms have
            //differensts type... it works man ill just leave this.
        }
    };
    Ok(pname)
}
