use {
    anchor_lang::{
        error::ErrorCode, prelude::Pubkey, solana_program::instruction::Instruction,
        system_program, AccountDeserialize, InstructionData, ToAccountMetas,
    },
    litesvm::{types::TransactionResult, LiteSVM},
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_profile::{
        accounts, error::ProfileError, instruction, Profile, MAX_LINKS, MAX_URL_LEN, PROFILE_SEED,
    },
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

const ONE_SOL: u64 = 1_000_000_000;
// LiteSVM charges 5000 lamports per signature, like the real network.
const FEE: u64 = 5_000;

// A fresh runtime with our program loaded, and two funded wallets: Alice and Bob.
fn setup() -> (LiteSVM, Keypair, Keypair) {
    let mut svm = LiteSVM::new();
    let program = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/solana_profile.so"
    ));
    svm.add_program(solana_profile::id(), program).unwrap();
    let alice = Keypair::new();
    let bob = Keypair::new();
    svm.airdrop(&alice.pubkey(), 10 * ONE_SOL).unwrap();
    svm.airdrop(&bob.pubkey(), 10 * ONE_SOL).unwrap();
    (svm, alice, bob)
}

// Same seeds as the program.
fn profile_pda(owner: &Pubkey) -> Pubkey {
    let seeds: &[&[u8]] = &[PROFILE_SEED, owner.as_ref()];
    Pubkey::find_program_address(seeds, &solana_profile::id()).0
}

fn send(
    svm: &mut LiteSVM,
    signer: &Keypair,
    data: impl InstructionData,
    accounts: impl ToAccountMetas,
) -> TransactionResult {
    let ix = Instruction::new_with_bytes(
        solana_profile::id(),
        &data.data(),
        accounts.to_account_metas(None),
    );
    svm.expire_blockhash();
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&signer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[signer]).unwrap();
    svm.send_transaction(tx)
}

fn create_profile(svm: &mut LiteSVM, owner: &Keypair, name: &str, bio: &str) -> TransactionResult {
    let accounts = accounts::CreateProfile {
        owner: owner.pubkey(),
        profile: profile_pda(&owner.pubkey()),
        system_program: system_program::ID,
    };
    let data = instruction::CreateProfile {
        name: name.to_string(),
        bio: bio.to_string(),
    };
    send(svm, owner, data, accounts)
}

fn add_link(svm: &mut LiteSVM, owner: &Keypair, label: &str, url: &str) -> TransactionResult {
    let accounts = accounts::AddLink {
        owner: owner.pubkey(),
        profile: profile_pda(&owner.pubkey()),
        system_program: system_program::ID,
    };
    let data = instruction::AddLink {
        label: label.to_string(),
        url: url.to_string(),
    };
    send(svm, owner, data, accounts)
}

fn remove_link(svm: &mut LiteSVM, owner: &Keypair, index: u8) -> TransactionResult {
    let accounts = accounts::RemoveLink {
        owner: owner.pubkey(),
        profile: profile_pda(&owner.pubkey()),
        system_program: system_program::ID,
    };
    send(svm, owner, instruction::RemoveLink { index }, accounts)
}

fn update_bio(svm: &mut LiteSVM, owner: &Keypair, bio: &str) -> TransactionResult {
    let accounts = accounts::UpdateBio {
        owner: owner.pubkey(),
        profile: profile_pda(&owner.pubkey()),
        system_program: system_program::ID,
    };
    let data = instruction::UpdateBio {
        bio: bio.to_string(),
    };
    send(svm, owner, data, accounts)
}

fn fetch<T: AccountDeserialize>(svm: &LiteSVM, address: &Pubkey) -> T {
    let account = svm.get_account(address).unwrap();
    T::try_deserialize(&mut account.data.as_slice()).unwrap()
}

// How many bytes the account has on-chain.
fn data_len(svm: &LiteSVM, address: &Pubkey) -> usize {
    svm.get_account(address).unwrap().data.len()
}

fn lamports(svm: &LiteSVM, address: &Pubkey) -> u64 {
    svm.get_balance(address).unwrap()
}

// The rent-exempt minimum for an account of this many bytes.
fn rent(svm: &LiteSVM, size: usize) -> u64 {
    svm.minimum_balance_for_rent_exemption(size)
}

// What a link really takes on-chain: two strings, each with its 4-byte length first.
fn link_len(label: &str, url: &str) -> usize {
    4 + label.len() + 4 + url.len()
}

fn assert_error(result: TransactionResult, error: impl Into<u32>) {
    let logs = result.unwrap_err().meta.logs.join("\n");
    let number = format!("Error Number: {}.", error.into());
    assert!(logs.contains(&number), "expected {number}\n{logs}");
}

fn assert_logs_contain(result: TransactionResult, text: &str) {
    let logs = result.unwrap_err().meta.logs.join("\n");
    assert!(logs.contains(text), "expected {text:?}\n{logs}");
}

const GITHUB: &str = "https://github.com/alice";
const BLOG: &str = "https://alice.dev";

#[test]
fn the_account_grows_and_shrinks_with_its_content() {
    let (mut svm, alice, _) = setup();
    let profile = profile_pda(&alice.pubkey());

    create_profile(&mut svm, &alice, "Alice", "Rust dev").unwrap();
    let size = data_len(&svm, &profile);
    assert_eq!(size, Profile::BASE_SPACE + "Alice".len() + "Rust dev".len());
    assert_eq!(lamports(&svm, &profile), rent(&svm, size));

    let balance = lamports(&svm, &alice.pubkey());
    add_link(&mut svm, &alice, "GitHub", GITHUB).unwrap();
    add_link(&mut svm, &alice, "Blog", BLOG).unwrap();
    let grown = data_len(&svm, &profile);
    assert_eq!(
        grown,
        size + link_len("GitHub", GITHUB) + link_len("Blog", BLOG)
    );
    assert_eq!(lamports(&svm, &profile), rent(&svm, grown));
    let paid = rent(&svm, grown) - rent(&svm, size);
    assert_eq!(lamports(&svm, &alice.pubkey()), balance - 2 * FEE - paid);

    let long_bio = "Rust dev. Writing about Solana accounts, bytes and rent.";
    update_bio(&mut svm, &alice, long_bio).unwrap();
    assert_eq!(
        data_len(&svm, &profile),
        grown - "Rust dev".len() + long_bio.len()
    );
    update_bio(&mut svm, &alice, "Rust").unwrap();
    assert_eq!(
        data_len(&svm, &profile),
        grown - "Rust dev".len() + "Rust".len()
    );

    let size = data_len(&svm, &profile);
    let balance = lamports(&svm, &alice.pubkey());
    remove_link(&mut svm, &alice, 0).unwrap();
    let shrunk = data_len(&svm, &profile);
    assert_eq!(shrunk, size - link_len("GitHub", GITHUB));
    assert_eq!(lamports(&svm, &profile), rent(&svm, shrunk));
    let refund = rent(&svm, size) - rent(&svm, shrunk);
    assert_eq!(lamports(&svm, &alice.pubkey()), balance - FEE + refund);

    let state: Profile = fetch(&svm, &profile);
    assert_eq!(state.links.len(), 1);
    assert_eq!(state.links[0].label, "Blog");
}

#[test]
fn a_ninth_link_fails() {
    let (mut svm, alice, _) = setup();
    create_profile(&mut svm, &alice, "Alice", "Rust dev").unwrap();
    for i in 0..MAX_LINKS {
        add_link(&mut svm, &alice, &format!("Link {i}"), BLOG).unwrap();
    }
    let profile = profile_pda(&alice.pubkey());
    let size = data_len(&svm, &profile);

    let result = add_link(&mut svm, &alice, "One more", BLOG);

    assert_error(result, ProfileError::TooManyLinks);
    assert_eq!(data_len(&svm, &profile), size);
}

#[test]
fn a_url_over_the_limit_fails() {
    let (mut svm, alice, _) = setup();
    create_profile(&mut svm, &alice, "Alice", "Rust dev").unwrap();
    let profile = profile_pda(&alice.pubkey());
    let size = data_len(&svm, &profile);
    let url = format!("https://{}", "a".repeat(MAX_URL_LEN));

    let result = add_link(&mut svm, &alice, "Too long", &url);

    assert_error(result, ProfileError::UrlTooLong);
    assert_eq!(data_len(&svm, &profile), size);
}

#[test]
fn bob_cannot_edit_alices_profile() {
    let (mut svm, alice, bob) = setup();
    create_profile(&mut svm, &alice, "Alice", "Rust dev").unwrap();
    let profile = profile_pda(&alice.pubkey());
    let size = data_len(&svm, &profile);

    let accounts = accounts::AddLink {
        owner: bob.pubkey(),
        profile,
        system_program: system_program::ID,
    };
    let data = instruction::AddLink {
        label: "Spam".to_string(),
        url: BLOG.to_string(),
    };
    let result = send(&mut svm, &bob, data, accounts);

    assert_error(result, ErrorCode::ConstraintSeeds);
    assert_eq!(data_len(&svm, &profile), size);
}

#[test]
fn removing_a_missing_link_fails() {
    let (mut svm, alice, _) = setup();
    create_profile(&mut svm, &alice, "Alice", "Rust dev").unwrap();
    add_link(&mut svm, &alice, "GitHub", GITHUB).unwrap();
    add_link(&mut svm, &alice, "Blog", BLOG).unwrap();
    let profile = profile_pda(&alice.pubkey());
    let size = data_len(&svm, &profile);

    let result = remove_link(&mut svm, &alice, 5);

    assert_error(result, ProfileError::InvalidLinkIndex);
    assert_eq!(data_len(&svm, &profile), size);
}

#[test]
fn one_profile_per_wallet() {
    let (mut svm, alice, _) = setup();
    create_profile(&mut svm, &alice, "Alice", "Rust dev").unwrap();
    let profile = profile_pda(&alice.pubkey());
    let size = data_len(&svm, &profile);

    let result = create_profile(&mut svm, &alice, "Alice again", "");

    assert_logs_contain(result, "already in use");
    assert_eq!(data_len(&svm, &profile), size);
}
