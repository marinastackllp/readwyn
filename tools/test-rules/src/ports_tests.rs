use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};

use super::*;

const FOLDER: &str = "RYN_TEST_PORTS_FOLDER";
const SAYS: &str = "the block starts at ";

#[test]
fn the_system_gives_the_port_to_no_other_test() {
    let ports = [port_to_use_again(), port_to_use_again()];
    assert_ne!(ports[0], ports[1]);
    let first = first_port_of_the_system();
    assert!(ports.iter().all(|port| *port < first), "{ports:?}, {first}");
    assert!(FIRST_GIVEN_PORT <= first, "{first}");
}

fn first_port_of_the_system() -> u16 {
    if cfg!(target_os = "linux") {
        let range = fs::read_to_string("/proc/sys/net/ipv4/ip_local_port_range").unwrap();
        range.split_whitespace().next().unwrap().parse().unwrap()
    } else {
        FIRST_GIVEN_PORT
    }
}

#[test]
fn two_processes_get_different_ports_and_an_ended_process_frees_its_ports() {
    if let Some(folder) = std::env::var_os(FOLDER) {
        let block = Block::reserve(Path::new(&folder));
        println!("{SAYS}{}", block.ports.start);
        std::io::stdin().read_line(&mut String::new()).unwrap();
        return;
    }
    let folder = tempfile::tempdir().unwrap();
    let mut processes = [(); 2].map(|()| process_with_a_block(folder.path()));
    let firsts = processes.each_mut().map(first_of_its_block);
    assert_ne!(firsts[0], firsts[1]);

    let [ended, runs] = &mut processes;
    ended.kill().unwrap();
    ended.wait().unwrap();
    let block = Block::reserve(folder.path());
    assert_eq!(block.ports.start, firsts[0]);
    let third = Block::reserve(folder.path()).ports.start;
    assert!(!firsts.contains(&third), "{third}, {firsts:?}");
    runs.kill().unwrap();
    runs.wait().unwrap();
}

fn process_with_a_block(folder: &Path) -> Child {
    let test =
        "ports::tests::two_processes_get_different_ports_and_an_ended_process_frees_its_ports";
    Command::new(std::env::current_exe().unwrap())
        .args([test, "--exact", "--nocapture"])
        .env(FOLDER, folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap()
}

fn first_of_its_block(process: &mut Child) -> u16 {
    let lines = BufReader::new(process.stdout.take().unwrap()).lines();
    lines
        .map(|line| line.unwrap())
        .find_map(|line| Some(line.split_once(SAYS)?.1.parse().unwrap()))
        .expect("the process has a block")
}
