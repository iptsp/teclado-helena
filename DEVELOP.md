# Desenvolvimento



## Pré-requisitos
Pra compilar este projeto, as seguintes dependências devem estar instaladas em sua máquina:

* Rust (https://www.rust-lang.org/pt-BR/tools/install)
* Node 20.x (https://nodejs.org/en/download/)
* Wix, apenas no Windows (https://wixtoolset.org/docs/intro/)
* cargo-deb, apenas no Linux (`cargo install cargo-deb`)
* Git (https://git-scm.com/downloads)

## Instruções
Para executar em modo de desenvolvimento, utilize o comando
```./run.bat```

Para compilar para release, utilize o comando
```./build.bat```

Para gerar a documentação, utilize o comando
```./gendoc.bat```

### Linux
Gere o cliente web com `npm install` e `npm run build`, na pasta `client`. Depois:

* `cargo run` executa em modo de desenvolvimento. No Wayland, é preciso ter acesso a `/dev/uinput`, liberado pela regra instalada com o pacote.
* `cargo deb` gera o instalador em `target/debian`.

O código específico de cada sistema fica nos arquivos `windows.rs` e `linux.rs` de `src/input`, `src/instance` e `src/window`. O restante é comum.
