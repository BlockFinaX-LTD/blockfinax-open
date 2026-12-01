//! # Transfer allow-list policy
//!
//! An OpenZeppelin smart-account policy for BlockFinaX organisation accounts.
//!
//! An organisation account gives its operators a context rule scoped to the
//! USDC contract, so that buying cover can move the premium. Without this
//! policy that rule would also let an operator send the company's USDC to any
//! address, which is a withdrawal. With it, the rule can only ever do one
//! thing: `transfer` from the organisation account to a listed recipient, which
//! in practice is a BlockFinaX pool contract. Withdrawals to outside addresses
//! stay with the admins' rule.
//!
//! Like OpenZeppelin's own policies, one deployment serves every account: state
//! is keyed by `(smart_account, context_rule_id)`.
//!
//! What `enforce` checks, in order:
//! 1. the smart account authorised this call;
//! 2. at least one of the rule's signers authenticated (a rule with policies
//!    defers its signer requirement to them, so this policy must check it);
//! 3. the context is a call to the rule's own contract;
//! 4. the function is `transfer` (not `approve`, `burn` or anything else, so an
//!    allowance cannot become a back door);
//! 5. the sender is the smart account itself;
//! 6. the recipient is a plain address on the allow list (a muxed or unlisted
//!    recipient is refused);
//! 7. the amount is not negative.
#![no_std]

mod contract;
#[cfg(test)]
mod test;

pub use contract::*;
