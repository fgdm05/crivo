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

    let parse : u64 = args[1].parse().unwrap();
    if parse > 32 || parse < 1 {
        eprintln!("Valor de cálculo limitado, use um valor entre 1 até 32");
        return;
    }
    
    let n = (2_u64.pow(parse.try_into().unwrap()) - 1) as usize;
    let limite = (n as f64).sqrt() as usize;
    let mut crivo = bitvec![usize, Lsb0; 1; n/2 + 1];
    //    [2=true, numeros impares] => estrutura do bitvec!
    // p:  2  3  5  7  9  11 13
    // i: [0][1][2][3][4][5][6]
    // p = 2 * i + 1
    // p = 2 <=> i = 0
    
    for i in 1..=limite/2 {
        if crivo[i] {
            let p = 2*i+1;
            for j in (p*p..=n).step_by(2*p) {
                let idx = (j - 1)/2;
                crivo.set(idx, false);
            }     
        }
    }
/*
    for(i, bit) in crivo.iter().enumerate() {
        if *bit {
            let a = if i == 0 { 2 } else {2*i+1};
            print!("{a} ");
        }
    }
*/
}
