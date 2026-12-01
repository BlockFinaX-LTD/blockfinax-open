extern crate std;

use soroban_sdk::{
    auth::{Context, ContractContext},
    symbol_short,
    testutils::Address as _,
    vec, Address, Env, IntoVal, String, Symbol, Vec,
};
use stellar_accounts::smart_account::{ContextRule, ContextRuleType, Signer};

use crate::{AllowlistError, TransferAllowlistParams, TransferAllowlistPolicy, TransferAllowlistPolicyClient};

struct Setup {
    e: Env,
    id: Address,
    account: Address,
    usdc: Address,
    pool: Address,
    rate_pool: Address,
    rule: ContextRule,
}

fn rule(e: &Env, id: u32, context_type: ContextRuleType) -> ContextRule {
    ContextRule {
        id,
        context_type,
        name: String::from_str(e, "operators-usdc"),
        signers: vec![e, Signer::Delegated(Address::generate(e))],
        signer_ids: Vec::new(e),
        policies: Vec::new(e),
        policy_ids: Vec::new(e),
        valid_until: None,
    }
}

fn signers(e: &Env) -> Vec<Signer> {
    vec![e, Signer::Delegated(Address::generate(e))]
}

fn call(_e: &Env, contract: &Address, fn_name: Symbol, args: Vec<soroban_sdk::Val>) -> Context {
    Context::Contract(ContractContext { contract: contract.clone(), fn_name, args })
}

fn transfer(e: &Env, token: &Address, from: &Address, to: &Address, amount: i128) -> Context {
    call(e, token, symbol_short!("transfer"), vec![e, from.into_val(e), to.into_val(e), amount.into_val(e)])
}

/// A policy with the allow list [pool, rate_pool] installed on a USDC rule.
fn setup() -> Setup {
    let e = Env::default();
    e.mock_all_auths();
    let id = e.register(TransferAllowlistPolicy, ());
    let client = TransferAllowlistPolicyClient::new(&e, &id);
    let account = Address::generate(&e);
    let usdc = Address::generate(&e);
    let pool = Address::generate(&e);
    let rate_pool = Address::generate(&e);
    let rule = rule(&e, 2, ContextRuleType::CallContract(usdc.clone()));
    client.install(&TransferAllowlistParams { recipients: vec![&e, pool.clone(), rate_pool.clone()] }, &rule, &account);
    Setup { e, id, account, usdc, pool, rate_pool, rule }
}

impl Setup {
    fn client(&self) -> TransferAllowlistPolicyClient<'_> {
        TransferAllowlistPolicyClient::new(&self.e, &self.id)
    }
}

#[test]
fn allows_paying_a_listed_pool() {
    let s = setup();
    s.client().enforce(&transfer(&s.e, &s.usdc, &s.account, &s.pool, 1_000), &signers(&s.e), &s.rule, &s.account);
    s.client().enforce(&transfer(&s.e, &s.usdc, &s.account, &s.rate_pool, 1), &signers(&s.e), &s.rule, &s.account);
}

#[test]
fn allows_a_zero_amount() {
    let s = setup();
    s.client().enforce(&transfer(&s.e, &s.usdc, &s.account, &s.pool, 0), &signers(&s.e), &s.rule, &s.account);
}

#[test]
fn refuses_paying_an_outside_address() {
    let s = setup();
    let outsider = Address::generate(&s.e);
    let r = s.client().try_enforce(&transfer(&s.e, &s.usdc, &s.account, &outsider, 1_000), &signers(&s.e), &s.rule, &s.account);
    assert_eq!(r, Err(Ok(AllowlistError::RecipientNotAllowed.into())));
}

#[test]
fn refuses_a_transfer_from_someone_else() {
    let s = setup();
    let other = Address::generate(&s.e);
    let r = s.client().try_enforce(&transfer(&s.e, &s.usdc, &other, &s.pool, 1_000), &signers(&s.e), &s.rule, &s.account);
    assert_eq!(r, Err(Ok(AllowlistError::WrongSender.into())));
}

#[test]
fn refuses_approve_so_an_allowance_cannot_be_a_back_door() {
    let s = setup();
    let ctx = call(&s.e, &s.usdc, symbol_short!("approve"), vec![&s.e, s.account.into_val(&s.e), s.pool.into_val(&s.e), 1_000i128.into_val(&s.e), 100u32.into_val(&s.e)]);
    let r = s.client().try_enforce(&ctx, &signers(&s.e), &s.rule, &s.account);
    assert_eq!(r, Err(Ok(AllowlistError::NotATransfer.into())));
}

#[test]
fn refuses_other_token_functions() {
    let s = setup();
    let ctx = call(&s.e, &s.usdc, symbol_short!("burn"), vec![&s.e, s.account.into_val(&s.e), 1_000i128.into_val(&s.e)]);
    let r = s.client().try_enforce(&ctx, &signers(&s.e), &s.rule, &s.account);
    assert_eq!(r, Err(Ok(AllowlistError::NotATransfer.into())));
}

#[test]
fn refuses_a_call_to_a_different_contract() {
    let s = setup();
    let other_token = Address::generate(&s.e);
    let r = s.client().try_enforce(&transfer(&s.e, &other_token, &s.account, &s.pool, 1_000), &signers(&s.e), &s.rule, &s.account);
    assert_eq!(r, Err(Ok(AllowlistError::WrongContract.into())));
}

#[test]
fn refuses_when_no_signer_authenticated() {
    let s = setup();
    let none: Vec<Signer> = Vec::new(&s.e);
    let r = s.client().try_enforce(&transfer(&s.e, &s.usdc, &s.account, &s.pool, 1_000), &none, &s.rule, &s.account);
    assert_eq!(r, Err(Ok(AllowlistError::NoAuthenticatedSigner.into())));
}

#[test]
fn refuses_a_negative_amount() {
    let s = setup();
    let r = s.client().try_enforce(&transfer(&s.e, &s.usdc, &s.account, &s.pool, -1), &signers(&s.e), &s.rule, &s.account);
    assert_eq!(r, Err(Ok(AllowlistError::NegativeAmount.into())));
}

#[test]
fn refuses_an_account_that_never_installed_it() {
    let s = setup();
    let stranger = Address::generate(&s.e);
    let r = s.client().try_enforce(&transfer(&s.e, &s.usdc, &stranger, &s.pool, 1), &signers(&s.e), &s.rule, &stranger);
    assert_eq!(r, Err(Ok(AllowlistError::NotInstalled.into())));
}

#[test]
fn install_refuses_a_default_rule() {
    let s = setup();
    let any = rule(&s.e, 0, ContextRuleType::Default);
    let r = s.client().try_install(&TransferAllowlistParams { recipients: vec![&s.e, s.pool.clone()] }, &any, &s.account);
    assert_eq!(r, Err(Ok(AllowlistError::OnlyCallContractAllowed.into())));
}

#[test]
fn install_refuses_bad_lists_and_reinstall() {
    let s = setup();
    let fresh = rule(&s.e, 7, ContextRuleType::CallContract(s.usdc.clone()));
    let empty: Vec<Address> = Vec::new(&s.e);
    assert_eq!(s.client().try_install(&TransferAllowlistParams { recipients: empty }, &fresh, &s.account), Err(Ok(AllowlistError::NoRecipients.into())));
    let dup = vec![&s.e, s.pool.clone(), s.pool.clone()];
    assert_eq!(s.client().try_install(&TransferAllowlistParams { recipients: dup }, &fresh, &s.account), Err(Ok(AllowlistError::DuplicateRecipient.into())));
    let mut many = Vec::new(&s.e);
    for _ in 0..11 { many.push_back(Address::generate(&s.e)); }
    assert_eq!(s.client().try_install(&TransferAllowlistParams { recipients: many }, &fresh, &s.account), Err(Ok(AllowlistError::TooManyRecipients.into())));
    let again = TransferAllowlistParams { recipients: vec![&s.e, s.pool.clone()] };
    assert_eq!(s.client().try_install(&again, &s.rule, &s.account), Err(Ok(AllowlistError::AlreadyInstalled.into())));
}

#[test]
fn set_recipients_replaces_the_list() {
    let s = setup();
    let new_pool = Address::generate(&s.e);
    s.client().set_recipients(&vec![&s.e, new_pool.clone()], &s.rule, &s.account);
    assert_eq!(s.client().get_recipients(&s.rule.id, &s.account), vec![&s.e, new_pool.clone()]);
    s.client().enforce(&transfer(&s.e, &s.usdc, &s.account, &new_pool, 5), &signers(&s.e), &s.rule, &s.account);
    let r = s.client().try_enforce(&transfer(&s.e, &s.usdc, &s.account, &s.pool, 5), &signers(&s.e), &s.rule, &s.account);
    assert_eq!(r, Err(Ok(AllowlistError::RecipientNotAllowed.into())));
}

#[test]
fn uninstall_removes_the_settings() {
    let s = setup();
    s.client().uninstall(&s.rule, &s.account);
    let r = s.client().try_get_recipients(&s.rule.id, &s.account);
    assert_eq!(r, Err(Ok(AllowlistError::NotInstalled.into())));
    assert_eq!(s.client().try_uninstall(&s.rule, &s.account), Err(Ok(AllowlistError::NotInstalled.into())));
}

#[test]
fn settings_are_per_account_and_per_rule() {
    let s = setup();
    let other_rule = rule(&s.e, 9, ContextRuleType::CallContract(s.usdc.clone()));
    let r = s.client().try_enforce(&transfer(&s.e, &s.usdc, &s.account, &s.pool, 1), &signers(&s.e), &other_rule, &s.account);
    assert_eq!(r, Err(Ok(AllowlistError::NotInstalled.into())));
}
