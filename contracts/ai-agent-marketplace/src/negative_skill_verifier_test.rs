#![cfg(test)]

use soroban_sdk::{testutils::Events, vec, Env, Symbol};

use crate::{
    contract::{AiAgentMarketplace, AiAgentMarketplaceClient},
    error::Error,
    test_support::{init_client, token},
};

#[test]
fn test_add_skill_verifier_non_admin_rejected() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, admin) = init_client(&env);
    let non_admin = token::create_user(&env, "non_admin");

    let verifier = token::create_user(&env, "verifier");

    let result = client.try_add_skill_verifier(&non_admin, &verifier);
    assert_eq!(result, Err(Ok(Error::Unauthorized)));

    // Verifier list must remain unchanged.
    assert!(!client.get_skill_verifiers().contains(&verifier));
}

#[test]
fn test_remove_skill_verifier_non_admin_rejected() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, admin) = init_client(&env);
    let non_admin = token::create_user(&env, "non_admin");
    let verifier = token::create_user(&env, "verifier");

    // Admin adds the verifier first.
    client.add_skill_verifier(&admin, &verifier);
    assert!(client.get_skill_verifiers().contains(&verifier));

    let result = client.try_remove_skill_verifier(&non_admin, &verifier);
    assert_eq!(result, Err(Ok(Error::Unauthorized)));

    // Verifier must still be a member.
    assert!(client.get_skill_verifiers().contains(&verifier));
}

#[test]
fn test_add_skill_verifier_twice_not_duplicated() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, admin) = init_client(&env);
    let verifier = token::create_user(&env, "verifier");

    client.add_skill_verifier(&admin, &verifier);
    assert_eq!(client.get_skill_verifiers(), vec![&env, verifier.clone()]);

    // Adding the same verifier again must not duplicate the entry.
    let result = client.try_add_skill_verifier(&admin, &verifier);
    assert!(result.is_ok() || result == Err(Ok(Error::AlreadyVerifier)));

    let verifiers = client.get_skill_verifiers();
    assert_eq!(verifiers.len(), 1);
    assert_eq!(verifiers.get(0).unwrap(), verifier);
}

#[test]
fn test_remove_skill_verifier_not_member() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, admin) = init_client(&env);
    let verifier = token::create_user(&env, "verifier");

    // Removing a verifier that was never added must not succeed silently.
    let result = client.try_remove_skill_verifier(&admin, &verifier);
    assert_eq!(result, Err(Ok(Error::NotVerifier)));

    assert!(!client.get_skill_verifiers().contains(&verifier));
}

#[test]
fn test_add_skill_verifier_emits_event() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, admin) = init_client(&env);
    let verifier = token::create_user(&env, "verifier");

    client.add_skill_verifier(&admin, &verifier);

    let events = env.events().all();
    let expected = vec![
        &env,
        (
            client.address.clone(),
            (Symbol::new(&env, "verifier_added"), verifier.clone()).into_val(&env),
            verifier.clone().into_val(&env),
        ),
    ];
    assert_eq!(events, expected);
}

#[test]
fn test_remove_skill_verifier_emits_event() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, admin) = init_client(&env);
    let verifier = token::create_user(&env, "verifier");

    client.add_skill_verifier(&admin, &verifier);
    client.remove_skill_verifier(&admin, &verifier);

    let events = env.events().all();
    let expected = vec![
        &env,
        (
            client.address.clone(),
            (Symbol::new(&env, "verifier_removed"), verifier.clone()).into_val(&env),
            verifier.clone().into_val(&env),
        ),
    ];
    assert_eq!(events, expected);
}