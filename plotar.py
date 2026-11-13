#!/usr/bin/env python3
"""Le o CSV gerado por medir_speedup.sh e plota tempo e speedup.

Uso: python3 plotar_speedup.py [resultados.csv] [saida.png]
Requer: matplotlib
"""
import csv
import sys
from collections import defaultdict

import matplotlib.pyplot as plt

entrada = sys.argv[1] if len(sys.argv) > 1 else "resultados.csv"
saida = sys.argv[2] if len(sys.argv) > 2 else "speedup.png"

dados = defaultdict(dict)
with open(entrada, newline="") as f:
    for linha in csv.DictReader(f):
        e = int(linha["expoente"])
        t = int(linha["threads"])
        dados[e][t] = (float(linha["media_s"]), float(linha["desvio_s"]))

expoentes = sorted(dados)
cmap = plt.get_cmap("viridis")
cores = {e: cmap(i / max(1, len(expoentes) - 1)) for i, e in enumerate(expoentes)}

fig, (ax_t, ax_s) = plt.subplots(1, 2, figsize=(13, 5))

max_threads = 0
for e in expoentes:
    ts = sorted(dados[e])
    max_threads = max(max_threads, ts[-1])
    medias = [dados[e][t][0] for t in ts]
    desvios = [dados[e][t][1] for t in ts]

    ax_t.errorbar(ts, medias, yerr=desvios, marker="o", capsize=3,
                  color=cores[e], label=f"2^{e}")

    t1, s1 = dados[e][1]
    sp = [t1 / m for m in medias]
    err = [
        s * (((s1 / t1) ** 2 + (d / m) ** 2) ** 0.5)
        for s, m, d in zip(sp, medias, desvios)
    ]
    ax_s.errorbar(ts, sp, yerr=err, marker="o", capsize=3,
                  color=cores[e], label=f"2^{e}")

ideal = list(range(1, max_threads + 1))
ax_s.plot(ideal, ideal, "k--", label="ideal")

ax_t.set_title("Tempo de execução")
ax_t.set_xlabel("Threads")
ax_t.set_ylabel("Tempo (s)")
ax_t.set_yscale("log")

ax_s.set_title("Speedup (T1 / Tn)")
ax_s.set_xlabel("Threads")
ax_s.set_ylabel("Speedup")

for ax in (ax_t, ax_s):
    ax.set_xticks(ideal)
    ax.grid(True, alpha=0.3)
ax_s.legend(title="n", ncol=2, fontsize=8)

fig.tight_layout()
fig.savefig(saida, dpi=150)
print(f"Grafico salvo em {saida}")
plt.show()