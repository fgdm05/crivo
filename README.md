# Crivo de erastótenes

# Otimização de memória
A otimização da memória foi feita com o bitvec para demarcar se o número é ou não composto.
O bitvec utiliza somente 1 bit para dizer se a posição do bitvec (que é o número a ser analisado) é ou não primo, 
isso faz com que ao invés de usar um int ou bool que utilizem 1 byte completo utilizem 8 vezes menos espaço.
Além disso, o bitvec foi alocado somente números ímpares para reduzir pela metade a necessidade de memória RAM no dispositivo.

# Estrutura do bitvec utilizado

| Indexação | |  |  |  |  |  |
| :--- | :---: | :---: | :---: | :---: | :---: |  ---: |
| bitvec | 2=true | ímpares primos | ... | ... | ... | ... | ... | 
| Número primo (p) | 2 | 3 | 5 | 7 | 9 | 11 | 13 |
| Índice bitvec (i) | 0 | 1 | 2 | 3 | 4 | 5 | 6 |

# Fórmula de indexação
p = 2*i + 1
p = 2 <=> i = 0
