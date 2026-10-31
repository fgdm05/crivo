use std::thread;
use bitvec::prelude::*;
fn main() {
    println!("Hello, world!");

    if let Ok(count) = thread::available_parallelism() {
        assert!(count.get() >= 1_usize);
        println!("{count} threads disponíveis");
    }
    // let n: u64 = 2_u64.pow(32) - 1;
    let n: u64 = 2_u64.pow(8) - 1;
    let mut crivo = bitvec![u8, Msb0;];
    crivo.push(false); // 0
    crivo.push(false); // 1
    crivo.push(true); // 2

    // iniciando já aplicando a primeira etapa do crivo
    for i in 2..n {
        if(i & 1) == 1 {
            crivo.push(false);
        } else {
            crivo.push(true);
        }
    }

    for i in 3..n {
        for j in i+1..n {
            if j % i == 0 {
                crivo.set(j.try_into().unwrap(), false);
            }
        }
    }

    for (i, bit) in crivo.iter().enumerate() {
        println!("Índice {}: {}", i, *bit);
    }
    for(i, bit) in crivo.iter().enumerate() {
        if(*bit) {
            print!("{i} ");
        }
    }
}
