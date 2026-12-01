use soroban_sdk::{
    auth::{Context, ContractContext},
    contract, contracterror, contractevent, contractimpl, contracttype, panic_with_error,
    symbol_short, Address, Env, TryFromVal, Vec,
};
use stellar_accounts::{
    policies::Policy,
    smart_account::{ContextRule, ContextRuleType, Signer},
};

/// The most recipients one rule may list. BlockFinaX needs two (the currency
/// pool and the rate pool); the cap keeps every check cheap.
pub const MAX_RECIPIENTS: u32 = 10;

const DAY_IN_LEDGERS: u32 = 17_280;
/// Keep the settings alive for 30 days at a time, renewing when under 29.
pub const ALLOWLIST_EXTEND_AMOUNT: u32 = 30 * DAY_IN_LEDGERS;
pub const ALLOWLIST_TTL_THRESHOLD: u32 = ALLOWLIST_EXTEND_AMOUNT - DAY_IN_LEDGERS;

/// Installation parameters: the addresses this rule may pay.
#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct TransferAllowlistParams {
    pub recipients: Vec<Address>,
}

#[contracttype]
pub enum StorageKey {
    AccountRule(Address, u32),
}

/// Codes 4100 and up, clear of OpenZeppelin's 3000 to 3227 range.
#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum AllowlistError {
    NotInstalled = 4100,
    AlreadyInstalled = 4101,
    NoRecipients = 4102,
    TooManyRecipients = 4103,
    OnlyCallContractAllowed = 4104,
    NoAuthenticatedSigner = 4105,
    NotATransfer = 4106,
    WrongSender = 4107,
    RecipientNotAllowed = 4108,
    NegativeAmount = 4109,
    DuplicateRecipient = 4110,
    WrongContract = 4111,
}

#[contractevent]
#[derive(Clone, Debug)]
pub struct AllowlistInstalled {
    #[topic]
    pub smart_account: Address,
    pub context_rule_id: u32,
    pub recipients: Vec<Address>,
}

#[contractevent]
#[derive(Clone, Debug)]
pub struct AllowlistChanged {
    #[topic]
    pub smart_account: Address,
    pub context_rule_id: u32,
    pub recipients: Vec<Address>,
}

#[contractevent]
#[derive(Clone, Debug)]
pub struct AllowlistUninstalled {
    #[topic]
    pub smart_account: Address,
    pub context_rule_id: u32,
}

fn key(smart_account: &Address, context_rule_id: u32) -> StorageKey {
    StorageKey::AccountRule(smart_account.clone(), context_rule_id)
}

fn read_recipients(e: &Env, smart_account: &Address, context_rule_id: u32) -> Vec<Address> {
    let k = key(smart_account, context_rule_id);
    let recipients: Vec<Address> = e
        .storage()
        .persistent()
        .get(&k)
        .unwrap_or_else(|| panic_with_error!(e, AllowlistError::NotInstalled));
    e.storage().persistent().extend_ttl(&k, ALLOWLIST_TTL_THRESHOLD, ALLOWLIST_EXTEND_AMOUNT);
    recipients
}

fn validate_recipients(e: &Env, recipients: &Vec<Address>) {
    if recipients.is_empty() {
        panic_with_error!(e, AllowlistError::NoRecipients)
    }
    if recipients.len() > MAX_RECIPIENTS {
        panic_with_error!(e, AllowlistError::TooManyRecipients)
    }
    for i in 0..recipients.len() {
        for j in (i + 1)..recipients.len() {
            if recipients.get_unchecked(i) == recipients.get_unchecked(j) {
                panic_with_error!(e, AllowlistError::DuplicateRecipient)
            }
        }
    }
}

fn require_call_contract(e: &Env, context_rule: &ContextRule) -> Address {
    match &context_rule.context_type {
        ContextRuleType::CallContract(target) => target.clone(),
        _ => panic_with_error!(e, AllowlistError::OnlyCallContractAllowed),
    }
}

#[contract]
pub struct TransferAllowlistPolicy;

#[contractimpl]
impl Policy for TransferAllowlistPolicy {
    type AccountParams = TransferAllowlistParams;

    fn enforce(
        e: &Env,
        context: Context,
        authenticated_signers: Vec<Signer>,
        context_rule: ContextRule,
        smart_account: Address,
    ) {
        smart_account.require_auth();
        if authenticated_signers.is_empty() {
            panic_with_error!(e, AllowlistError::NoAuthenticatedSigner)
        }
        let rule_target = require_call_contract(e, &context_rule);
        let recipients = read_recipients(e, &smart_account, context_rule.id);

        let Context::Contract(ContractContext { contract, fn_name, args }) = context else {
            panic_with_error!(e, AllowlistError::NotATransfer)
        };
        if contract != rule_target {
            panic_with_error!(e, AllowlistError::WrongContract)
        }
        if fn_name != symbol_short!("transfer") || args.len() != 3 {
            panic_with_error!(e, AllowlistError::NotATransfer)
        }

        let from = Address::try_from_val(e, &args.get_unchecked(0))
            .unwrap_or_else(|_| panic_with_error!(e, AllowlistError::WrongSender));
        if from != smart_account {
            panic_with_error!(e, AllowlistError::WrongSender)
        }

        // A muxed recipient does not decode as a plain Address and is refused.
        let to = Address::try_from_val(e, &args.get_unchecked(1))
            .unwrap_or_else(|_| panic_with_error!(e, AllowlistError::RecipientNotAllowed));
        if !recipients.contains(&to) {
            panic_with_error!(e, AllowlistError::RecipientNotAllowed)
        }

        let amount = i128::try_from_val(e, &args.get_unchecked(2))
            .unwrap_or_else(|_| panic_with_error!(e, AllowlistError::NotATransfer));
        if amount < 0 {
            panic_with_error!(e, AllowlistError::NegativeAmount)
        }
    }

    fn install(
        e: &Env,
        install_params: Self::AccountParams,
        context_rule: ContextRule,
        smart_account: Address,
    ) {
        smart_account.require_auth();
        require_call_contract(e, &context_rule);
        validate_recipients(e, &install_params.recipients);
        let k = key(&smart_account, context_rule.id);
        if e.storage().persistent().has(&k) {
            panic_with_error!(e, AllowlistError::AlreadyInstalled)
        }
        e.storage().persistent().set(&k, &install_params.recipients);
        e.storage().persistent().extend_ttl(&k, ALLOWLIST_TTL_THRESHOLD, ALLOWLIST_EXTEND_AMOUNT);
        AllowlistInstalled {
            smart_account,
            context_rule_id: context_rule.id,
            recipients: install_params.recipients,
        }
        .publish(e);
    }

    fn uninstall(e: &Env, context_rule: ContextRule, smart_account: Address) {
        smart_account.require_auth();
        let k = key(&smart_account, context_rule.id);
        if !e.storage().persistent().has(&k) {
            panic_with_error!(e, AllowlistError::NotInstalled)
        }
        e.storage().persistent().remove(&k);
        AllowlistUninstalled { smart_account, context_rule_id: context_rule.id }.publish(e);
    }
}

#[contractimpl]
impl TransferAllowlistPolicy {
    /// The recipients a rule may pay.
    pub fn get_recipients(e: Env, context_rule_id: u32, smart_account: Address) -> Vec<Address> {
        read_recipients(&e, &smart_account, context_rule_id)
    }

    /// Replace a rule's recipients (for example when a new pool goes live).
    /// Authorised by the smart account, so by its admins.
    pub fn set_recipients(
        e: Env,
        recipients: Vec<Address>,
        context_rule: ContextRule,
        smart_account: Address,
    ) {
        smart_account.require_auth();
        require_call_contract(&e, &context_rule);
        validate_recipients(&e, &recipients);
        let k = key(&smart_account, context_rule.id);
        if !e.storage().persistent().has(&k) {
            panic_with_error!(&e, AllowlistError::NotInstalled)
        }
        e.storage().persistent().set(&k, &recipients);
        e.storage().persistent().extend_ttl(&k, ALLOWLIST_TTL_THRESHOLD, ALLOWLIST_EXTEND_AMOUNT);
        AllowlistChanged { smart_account, context_rule_id: context_rule.id, recipients }.publish(&e);
    }
}
