use std::fs::{self, DirEntry, File, ReadDir, read_dir};
use std::io::BufReader;
use std::io::Error;
use std::io::prelude::*;
use std::path::{Path, PathBuf};

struct Proccess {
    pid: u32,
    name: String,
    memory: Option<i32>,
}
fn main() {
    proc_list();
}

fn proc_list() {
    let folders = if let Ok(readir) = read_dir("/proc") {
        readir
    } else {
        panic!("shit");
    };
    for dir in folders {
        match dir {
            Ok(dir) => {
                let mut path = dir.path();
                dbg!(&path);
                path.push("/status");
                read_name(path);
            }
            Err(error) => {
                println!("error{error}");
            }
        };
    }
}

fn read_name(path: PathBuf) {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(err) => {
            panic!("couldnt open file: {}", err);
        }
    };
    let mut bufreader = BufReader::new(file);
    let mut line = String::new(); //LA DONNE LUS EST STOCKE DANS LINE IM SO DUMB
    let mut is_read = false;
    loop {
        line.clear();
        match bufreader.read_line(&mut line) {
            Ok(_bytes_read) => {
                if line.contains("Name") || line.contains("PID") {
                    println!("{line}");
                    is_read = true;
                } else if is_read {
                    break;
                }
            }
            Err(error) => {
                println!("error happened: {error}");
                break;
            }
        }
    }
}
