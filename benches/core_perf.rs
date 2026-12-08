use ps1_emulator::cpu::{memory::{Memory, Ps1Memory, TestMemory}, CpuState};
use std::hint::black_box;
use std::time::Instant;

fn main() {
    const BASE: u32 = 0x1000;
    const ITERATIONS: u64 = 5_000_000;

    // J BASE followed by its architectural delay-slot instruction (ADDIU r1,r1,1).
    let mut code = TestMemory::new(BASE, 8);
    code.load_words(BASE, &[0x0800_0400, 0x2421_0001]).expect("load CPU benchmark");
    let mut cpu = CpuState::new(BASE);
    let start = Instant::now();
    for _ in 0..(ITERATIONS * 2) {
        black_box(cpu.step(&mut code).expect("execute benchmark instruction"));
    }
    let cpu_elapsed = start.elapsed();
    println!(
        "cpu: {} instructions in {:.3}s ({:.2} MIPS)",
        ITERATIONS * 2,
        cpu_elapsed.as_secs_f64(),
        (ITERATIONS * 2) as f64 / cpu_elapsed.as_secs_f64() / 1_000_000.0
    );
    assert_eq!(cpu.reg(1), ITERATIONS as u32);

    let mut memory = Ps1Memory::new();
    let start = Instant::now();
    for value in 0..ITERATIONS as u32 {
        memory.write_word(0x100, black_box(value)).expect("write RAM");
        black_box(memory.read_word(0x100).expect("read RAM"));
    }
    let memory_elapsed = start.elapsed();
    println!(
        "memory: {} aligned read+write pairs in {:.3}s ({:.2} M pairs/s)",
        ITERATIONS,
        memory_elapsed.as_secs_f64(),
        ITERATIONS as f64 / memory_elapsed.as_secs_f64() / 1_000_000.0
    );
}
