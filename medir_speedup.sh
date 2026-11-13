#!/usr/bin/env bash
# Mede o tempo do crivo para 2^EXP_MIN .. 2^EXP_MAX com 1..THREADS_MAX threads,
# REPS repeticoes cada, e salva media e desvio-padrao em um CSV.
#
# Uso: ./medir_speedup.sh [caminho_do_binario]
# Variaveis opcionais: EXP_MIN EXP_MAX THREADS_MAX REPS OUT
#   ex.: EXP_MAX=28 OUT=teste.csv ./medir_speedup.sh

set -euo pipefail
export LC_ALL=C

EXP_MIN=${EXP_MIN:-20}
EXP_MAX=${EXP_MAX:-32}
THREADS_MAX=${THREADS_MAX:-8}
REPS=${REPS:-3}
OUT=${OUT:-resultados.csv}

BIN=${1:-}
if [[ -z "$BIN" ]]; then
    cargo build --release
    nome=$(sed -n 's/^name *= *"\(.*\)"/\1/p' Cargo.toml | head -n1)
    BIN="./target/release/$nome"
fi

if [[ ! -x "$BIN" ]]; then
    echo "Binario nao encontrado ou sem permissao de execucao: $BIN" >&2
    exit 1
fi

echo "expoente,threads,media_s,desvio_s,amostras_s" > "$OUT"

for (( e = EXP_MIN; e <= EXP_MAX; e++ )); do
    for (( t = 1; t <= THREADS_MAX; t++ )); do
        tempos=()
        for (( r = 1; r <= REPS; r++ )); do
            ini=$(date +%s%N)
            "$BIN" "$e" "$t" > /dev/null
            fim=$(date +%s%N)
            tempos+=( "$(awk -v d=$(( fim - ini )) 'BEGIN { printf "%.6f", d / 1e9 }')" )
        done

        # media e desvio-padrao amostral (n-1)
        resumo=$(printf '%s\n' "${tempos[@]}" | awk '
            { x[NR] = $1; soma += $1 }
            END {
                m = soma / NR
                for (i = 1; i <= NR; i++) q += (x[i] - m) ^ 2
                s = (NR > 1) ? sqrt(q / (NR - 1)) : 0
                printf "%.6f,%.6f", m, s
            }')

        amostras=$(IFS=';'; echo "${tempos[*]}")
        echo "$e,$t,$resumo,$amostras" >> "$OUT"
        echo "2^$e  threads=$t  ->  $resumo  (media,desvio em s)"
    done
done

echo "Resultados salvos em $OUT"