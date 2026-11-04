use std::thread;
use bitvec::prelude::*;
use std::env;

fn main() {    
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("prog <expoente> <threads>");
        return;
    }

    let arg_thrds: usize = args[2].parse().unwrap();

    if let Ok(count) = thread::available_parallelism() {
        assert!(count.get() >= 1_usize);
        println!("{count} threads disponíveis");
        println!("{arg_thrds} selecionadas");
    }
    // let n: u64 = 2_u64.pow(32) - 1;
    
    let parse : u64 = args[1].parse().unwrap();
    if parse > 32 || parse < 1 {
        eprintln!("Valor de cálculo limitado, use um valor entre 1 até 32");
        return;
    }
    
    let n = (2_u64.pow(parse.try_into().unwrap()) - 1) as usize;
    let limite = (n as f64).sqrt() as usize;
    let mut crivo = bitvec![u8, Msb0; 1; n + 1];
    crivo.push(false); // 0
    crivo.push(false); // 1
    
    for i in (4..=n).step_by(2) {
        crivo.set(i, false);
    }

    for i in 3..=limite {
        if crivo[i] {
            for j in (i*i..=n).step_by(2*i) {
                crivo.set(j, false);
            }     
        }
    }

    // for (i, bit) in crivo.iter().enumerate() {
    //     println!("Índice {}: {}", i, *bit);
    // }
    for(i, bit) in crivo.iter().enumerate() {
        if *bit {
            print!("{i} ");
        }
    }
}
