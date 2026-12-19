#![cfg(test)]

use soroban_sdk::{
    contract, contractimpl, contracttype,
    testutils::Address as _,
    token::{StellarAssetClient, TokenClient},
    Address, Env, Vec,
};

use super::{AiAgentMarketplace, AiAgentMarketplaceClient};

pub fn token(e: &Env) -> Address {
    let issuer = Address::generate(e);
    e.register_stellar_asset_contract_v2(issuer).address()
}

pub fn init_client(e: &Env, admin: &Address, usdc: &Address) -> AiAgentMarketplaceClient<'_> {
    let id = e.register_contract(None, AiAgentMarketplace);
    let client = AiAgentMarketplaceClient::new(e, &id);
    client
        .initialize(
            admin,
            usdc,
            &100,
            &10_000_000,
            &30,
            &7,
            admin,
            admin,
            &0,
            &200,
            &30,
            &Vec::new(e),
            &false,
        )
        .expect("initialize");
    client
}

/// Shared helper for authorisation tests.
///
/// Invokes `call` **without** `mock_all_auths` and asserts that it fails both
/// when the required signer is absent and when a different (wrong) address
/// signs. This keeps per-entrypoint auth tests short and avoids blanket
/// `mock_all_auths` masking missing-auth bugs.
///
/// `call` is invoked twice: once with no auth mocked at all, and once with
/// `wrong_signer` mocked as the only authoriser. In both cases the call must
/// return `Err`.
pub fn assert_requires_auth<F>(e: &Env, wrong_signer: &Address, call: F)
where
    F: Fn() -> Result<(), soroban_sdk::Error>,
{
    // 1. No signer present at all -> must fail.
    let absent = call();
    assert!(
        absent.is_err(),
        "entrypoint succeeded without the required signer"
    );

    // 2. A different address signs -> must fail.
    e.mock_auths(&[soroban_sdk::testutils::MockAuth {
        address: wrong_signer,
        invoke: &soroban_sdk::testutils::MockAuthInvoke {
            contract: &wrong_signer.clone(),
            fn_name: "noop",
            args: ().into_val(e),
            sub_invokes: &[],
        },
    }]);
    let wrong = call();
    assert!(
        wrong.is_err(),
        "entrypoint succeeded when a different address signed"
    );
}

/// Mock token that behaves like a fee-on-transfer token: `transfer` moves less
/// than the requested amount (a 10% fee is withheld). Used by token edge-case
/// tests to detect short transfers or document fee-on-transfer tokens as
/// unsupported.
#[contracttype]
#[derive(Clone)]
pub enum ShortTransferDataKey {
    Balance(Address),
}

#[contract]
pub struct ShortTransferToken;

#[contractimpl]
impl ShortTransferToken {
    /// Mint `amount` to `to` (test-only helper).
    pub fn mint(e: Env, to: Address, amount: i128) {
        let key = ShortTransferDataKey::Balance(to);
        let prev: i128 = e.storage().persistent().get(&key).unwrap_or(0);
        e.storage().persistent().set(&key, &(prev + amount));
    }

    pub fn balance(e: Env, id: Address) -> i128 {
        e.storage()
            .persistent()
            .get(&ShortTransferDataKey::Balance(id))
            .unwrap_or(0)
    }

    /// Transfers only 90% of `amount` to `to`, simulating a fee-on-transfer
    /// token. Returns the amount actually transferred.
    pub fn transfer(e: Env, from: Address, to: Address, amount: i128) -> i128 {
        from.require_auth();
        let from_key = ShortTransferDataKey::Balance(from.clone());
        let from_bal: i128 = e.storage().persistent().get(&from_key).unwrap_or(0);
        assert!(from_bal >= amount, "insufficient balance");

        let fee = amount / 10;
        let sent = amount - fee;

        e.storage().persistent().set(&from_key, &(from_bal - amount));
        let to_key = ShortTransferDataKey::Balance(to);
        let to_bal: i128 = e.storage().persistent().get(&to_key).unwrap_or(0);
        e.storage().persistent().set(&to_key, &(to_bal + sent));
        sent
    }
}

/// Deploy the short-transfer (fee-on-transfer-like) mock token and return its
/// address.
pub fn short_transfer_token(e: &Env) -> Address {
    e.register_contract(None, ShortTransferToken)
}
</｜｜DSML｜｜ parameter>
</｜｜DSML｜｜ invoke>
</｜｜DSML｜｜ calls>