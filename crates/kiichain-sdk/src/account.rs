use crate::{Error, Result};
use bech32::{FromBase32, ToBase32, Variant};
use bip39::{Language, Mnemonic};
use k256::ecdsa::signature::Signer;
use k256::ecdsa::{Signature, SigningKey, VerifyingKey};
use rand_core::OsRng;
use ripemd::Ripemd160;
use sha2::{Digest, Sha256};

#[derive(Clone)]
pub struct Wallet {
    signing_key: SigningKey,
    prefix: String,
}

impl Wallet {
    pub fn generate(prefix: impl Into<String>) -> Result<(Mnemonic, Self)> {
        let mnemonic = Mnemonic::generate_in_with(&mut OsRng, Language::English, 24)?;
        let wallet = Self::from_mnemonic(&mnemonic, prefix)?;
        Ok((mnemonic, wallet))
    }

    pub fn from_mnemonic(mnemonic: &Mnemonic, prefix: impl Into<String>) -> Result<Self> {
        let seed = mnemonic.to_seed_normalized("");
        let key = SigningKey::from_slice(&seed[..32]).map_err(|err| Error::Crypto(err.to_string()))?;
        Ok(Self {
            signing_key: key,
            prefix: prefix.into(),
        })
    }

    pub fn from_private_key_hex(private_key: &str, prefix: impl Into<String>) -> Result<Self> {
        let bytes = hex::decode(private_key.trim_start_matches("0x"))
            .map_err(|err| Error::Crypto(err.to_string()))?;
        let signing_key = SigningKey::from_slice(&bytes).map_err(|err| Error::Crypto(err.to_string()))?;
        Ok(Self {
            signing_key,
            prefix: prefix.into(),
        })
    }

    pub fn private_key_hex(&self) -> String {
        hex::encode(self.signing_key.to_bytes())
    }

    pub fn verifying_key(&self) -> VerifyingKey {
        *self.signing_key.verifying_key()
    }

    pub fn public_key_compressed(&self) -> Vec<u8> {
        self.verifying_key().to_encoded_point(true).as_bytes().to_vec()
    }

    pub fn address(&self) -> Result<String> {
        public_key_to_address(&self.public_key_compressed(), &self.prefix)
    }

    pub fn sign(&self, bytes: &[u8]) -> Vec<u8> {
        let signature: Signature = self.signing_key.sign(bytes);
        signature.to_vec()
    }
}

pub fn public_key_to_address(public_key: &[u8], prefix: &str) -> Result<String> {
    let sha = Sha256::digest(public_key);
    let ripemd = Ripemd160::digest(sha);
    Ok(bech32::encode(prefix, ripemd.to_base32(), Variant::Bech32)?)
}

pub fn convert_address_prefix(address: &str, new_prefix: &str) -> Result<String> {
    let (_hrp, data, variant) = bech32::decode(address)?;
    let bytes = Vec::<u8>::from_base32(&data)?;
    Ok(bech32::encode(new_prefix, bytes.to_base32(), variant)?)
}

