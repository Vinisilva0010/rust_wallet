// MUDANÇA: Removemos 'Language' daqui porque não vamos mais usar explicitamente
use bip39::Mnemonic; 
use rand::RngCore;

fn main() {
    println!("🔐 Gerador de Carteira HD (Zanvexis Vault)\n");

    // 1. Gerar a Entropia (16 bytes = 128 bits = 12 palavras)
    let mut entropy = [0u8; 16]; 
    let mut rng = rand::thread_rng();
    rng.fill_bytes(&mut entropy);

    println!("1. Entropia Gerada (Segredo Interno):");
    println!("   {}\n", hex::encode(entropy));

    // 2. Gerar o Mnemônico
    // CORREÇÃO: Passamos APENAS a entropia. O idioma padrão já é inglês.
    let mnemonic = Mnemonic::from_entropy(&entropy).unwrap();
    
    println!("2. SEU MNEMÔNICO (GUARDE ISSO EM SEGREDO!):");
    println!("   ------------------------------------------------");
    println!("   {}", mnemonic); 
    println!("   ------------------------------------------------\n");

    // 3. Gerar a Seed
    let seed = mnemonic.to_seed("");
    
    println!("3. Seed Hexadecimal (Raiz da Árvore HD):");
    println!("   {}\n", hex::encode(&seed[0..32])); 

    println!("✅ Carteira gerada com sucesso!");
}