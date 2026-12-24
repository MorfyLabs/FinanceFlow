<div align="center">
  <img src="docs/banner.png" width="100%" alt="FinanceFlow para Windows: vendas com leitor de código de barras, estoque, contas a pagar e a receber, relatórios e backup. Os dados ficam no seu PC.">

  <p><strong>O caixa e o estoque da sua loja, num programa de Windows.<br>Sem conta e sem internet: os dados ficam só no seu computador.</strong></p>

  <p>
    <a href="https://github.com/MorfyLabs/FinanceFlow/releases/latest"><img src="https://img.shields.io/github/v/release/MorfyLabs/FinanceFlow?style=for-the-badge&logo=github&color=10b981" alt="Última versão"></a>
    <img src="https://img.shields.io/badge/Windows-10%20%2F%2011-0078D4?style=for-the-badge&logo=windows&logoColor=white" alt="Windows 10 e 11">
    <img src="https://img.shields.io/badge/Rust-stable-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
    <a href="LICENSE.md"><img src="https://img.shields.io/badge/Licen%C3%A7a-Propriet%C3%A1ria-047857?style=for-the-badge" alt="Licença proprietária"></a>
  </p>

  <p>
    <a href="https://github.com/MorfyLabs/FinanceFlow/releases/latest"><img src=".github/assets/baixar-windows.svg" alt="Baixar para Windows" width="240"></a>
    &nbsp;
    <a href="https://github.com/MorfyLabs/FinanceFlow/releases"><img src=".github/assets/todas-as-versoes.svg" alt="Ver todas as versões" width="240"></a>
  </p>

  <p>
    <a href="#o-que-faz">O que faz</a> ·
    <a href="#por-dentro">Por dentro</a> ·
    <a href="#instalar">Instalar</a> ·
    <a href="#desenvolver">Desenvolver</a> ·
    <a href="#termos-de-uso">Termos de uso</a>
  </p>
</div>

---

## O que faz

| | |
| --- | --- |
| 🛒 **Vendas** | Busca por nome ou código (funciona com leitor de código de barras), desconto, forma de pagamento, parcelas e fiado. A venda baixa o estoque e entra no caixa. |
| 📦 **Estoque** | Produtos com preço, custo e estoque mínimo, ajustes e histórico de cada item. |
| 🚚 **Compras** | Abastecem o estoque, atualizam o custo e saem do caixa. |
| 💰 **Financeiro** | Lançamentos pagos e pendentes, contas a receber e a pagar, poupança, categorias e orçamentos. |
| 📊 **Relatórios** | Por mês, trimestre, ano ou período escolhido, com lucro bruto das vendas, CSV e PDF. |
| 💾 **Backup** | Cópia do banco de dados em Configurações. |

## Por dentro

![Dashboard](docs/dashboard.png)

| Vendas | Estoque |
| --- | --- |
| ![Vendas](docs/vendas.png) | ![Estoque](docs/estoque.png) |

As imagens usam dados de exemplo.

## Instalar

Baixe o `FinanceFlow-Setup` na [última versão](https://github.com/MorfyLabs/FinanceFlow/releases/latest). O instalador ainda não tem assinatura digital, então o Windows pode avisar antes de abrir.

Os dados ficam em `%LOCALAPPDATA%\MorfyLabs\FinanceFlow`. Atualizar ou desinstalar não os apaga.

## Desenvolver

Precisa do [Rust](https://rustup.rs) e, no Windows, das ferramentas de C++ do Visual Studio.

```sh
cargo test
cargo run --release
cargo run -- --capturas capturas   # fotos das telas com dados de exemplo
```

## Termos de uso

© 2026 MorfyLabs. Todos os direitos reservados. Em resumo:

| Pode | Não pode sem autorização |
| --- | --- |
| Usar de graça, também na sua loja | Vender ou cobrar pelo programa |
| Instalar em quantos PCs seus quiser | Redistribuir o instalador por outro canal |
| Ler o código | Copiar o código ou criar produto derivado |
| | Usar o nome, o logo ou a marca |

O programa é fornecido sem garantia, não emite documento fiscal e o backup dos dados é por sua conta.
O texto completo está em [LICENSE.md](LICENSE.md). A fonte Inter segue a [licença OFL](crates/app/assets/fonts/LICENSE-Inter.txt).

---

<p align="center"><strong>FinanceFlow · MorfyLabs</strong><br><a href="https://morfy3d.com.br/labs">morfy3d.com.br/labs</a></p>
