use crate::evm::Evm;
use crate::Result;

#[derive(Debug, Clone)]
pub struct PrecompileAddresses {
    pub staking: String,
    pub distribution: String,
    pub bank: String,
    pub governance: String,
}

impl Default for PrecompileAddresses {
    fn default() -> Self {
        Self {
            staking: "0x0000000000000000000000000000000000000800".to_string(),
            distribution: "0x0000000000000000000000000000000000000801".to_string(),
            bank: "0x0000000000000000000000000000000000000802".to_string(),
            governance: "0x0000000000000000000000000000000000000803".to_string(),
        }
    }
}

#[derive(Clone)]
pub struct Precompiles {
    evm: Evm,
    addresses: PrecompileAddresses,
}

impl Precompiles {
    pub fn new(evm: Evm, addresses: PrecompileAddresses) -> Self {
        Self { evm, addresses }
    }

    pub async fn staking_call(&self, data: &str) -> Result<String> {
        self.evm.read_contract(&self.addresses.staking, data, None).await
    }

    pub async fn bank_call(&self, data: &str) -> Result<String> {
        self.evm.read_contract(&self.addresses.bank, data, None).await
    }

    pub async fn governance_call(&self, data: &str) -> Result<String> {
        self.evm.read_contract(&self.addresses.governance, data, None).await
    }

    pub fn addresses(&self) -> &PrecompileAddresses {
        &self.addresses
    }
}

