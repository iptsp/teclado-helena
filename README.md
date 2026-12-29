# ⌨️ Projeto THL - Teclado Helena

Teclado virtual com foco em acessibilidade.

![Ilustração do Teclado Helena em funcionamento em um tablet](teclado-helena.png)

O Teclado Helena é um teclado virtual com foco em acessibilidade, que pode ser facilmente instalado em PCs e operado remotamente através de um tablet. Desenvolvido para atender às necessidades de pessoas com coordenação motora limitada, o teclado implementa recursos que tornam a digitação uma tarefa mais acessível e menos frustrante.

## ✨ Recursos

- Teclas maiores
- Supressão de caracteres repetidos no pressionamento longo
- Modo "Teclas de aderência" nas teclas Ctrl, Shift e Windows
- Feedback sonoro com fala da tecla pressionada
- Feedback físico em tablets com suporte a vibração
- Sugestão de palavras com autocompletar
- Modo mouse com touchpad e rolagem

## 📦 Instalação

### Windows

1. Na página de [Releases](https://github.com/iptsp/teclado-helena/releases/latest), clique em `teclado-helena.msi` para iniciar o download do instalador mais recente.

2. Abra o instalador baixado. Se necessário, permita que o aplicativo faça alterações em seu dispositivo.

### Linux (Ubuntu, Debian e derivados)

1. Baixe o pacote `.deb` e abra-o com a loja de aplicativos do sistema.

2. Clique em Instalar e digite a sua senha. Não é preciso reiniciar o computador.

O layout de teclado do sistema deve ser o português do Brasil (ABNT2).

## 🖥️ Uso

1. Certifique-se que o tablet e seu computador estão na mesma rede Wi-Fi.

2. Abra o teclado pelo atalho na Área de trabalho ou menu Iniciar. Se necessário, permita que o aplicativo faça alterações em seu dispositivo.

3. Escaneie o QR Code exibido com o tablet.

Se a página não carregar no tablet, libere a porta 8080 (TCP) no firewall do computador.

## 🛠️ Desenvolvimento

Para instruções de desenvolvimento, consulte [DEVELOP.md](DEVELOP.md)