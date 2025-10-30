# Mint Tokens - Solana SPL Token Creator

![Project Banner](./assets/banner.png)

A comprehensive Solana Anchor program that enables users to create and mint custom SPL tokens with rich metadata support. Built with Anchor framework, this program integrates seamlessly with Metaplex Token Metadata standards for enhanced token functionality.

## 🚀 Features

- **Token Creation**: Create new SPL tokens with custom metadata (name, symbol, URI)
- **Automatic ATA Management**: Associated Token Accounts are created automatically when minting
- **Metadata Integration**: Full support for Metaplex Token Metadata v3 standards
- **Authority Management**: Configurable mint and freeze authorities
- **Decimal Precision**: Tokens created with 9 decimal places for precision
- **Cross-Program Integration**: CPI calls to SPL Token and Token Metadata programs
- **Comprehensive Testing**: Full test suite with TypeScript and Mocha
- **Well Documented**: Extensive inline documentation and comments

### Verifiable addresses (Devnet)
- Mint Address: [BikAsHyzpXGERKupnXUfe5GLX1t6cNDK1MBJ4q3ikpiS](https://explorer.solana.com/address/BikAsHyzpXGERKupnXUfe5GLX1t6cNDK1MBJ4q3ikpiS?cluster=devnet)
- Associated Token Account Address: [5ojqB6481VkTaaZA9jonJeL8xtsphk2PwxvzGNsgpgeC](https://explorer.solana.com/address/5ojqB6481VkTaaZA9jonJeL8xtsphk2PwxvzGNsgpgeC?cluster=devnet)

## 📋 Prerequisites

- **Rust**: Latest stable version (2021 edition)
- **Anchor**: v0.32.1 or later
- **Solana CLI**: Latest version
- **Node.js**: v16 or later
- **Yarn**: For package management

## 🛠 Installation

### 1. Clone the Repository

```bash
git clone https://github.com/kabir-fx/solana-mint-token-blueprint.git

cd solana-mint-token-blueprint
```

### 2. Install Dependencies

```bash
# Install Node.js dependencies
yarn install

# Install Anchor dependencies
anchor build
```

## 🚀 Usage

### Building the program

```bash
# Build the program
anchor build
```

### Testing the Program

```bash
# Run the test suite
anchor test --provider.cluster devnet
```

![Project Tests](./assets/tests.png)


## 🏗 Architecture

### Program Structure

```
programs/mint-tokens/
├── src/
│   ├── lib.rs                 # Main program entry point
│   └── instructions/
│       ├── mod.rs             # Instruction module exports
│       ├── create.rs          # Token creation logic
│       └── mint.rs            # Token minting logic
├── Cargo.toml                 # Rust dependencies
└── Xargo.toml                 # Cross-compilation config
```

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## 🔗 Links

- [Anchor Framework](https://www.anchor-lang.com/)
- [Solana Documentation](https://docs.solana.com/)
- [Metaplex Token Metadata](https://docs.metaplex.com/)
- [SPL Token Program](https://spl.solana.com/token)

---