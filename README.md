# On-chain "Link in Bio" Profile on Solana (Anchor realloc)

A "link in bio" profile where every wallet owns one account on Solana: a name, a bio and a list of links. The account starts with exactly the bytes its content needs, **grows** when a link is added or the bio gets longer, and **shrinks** when a link is removed or the bio gets shorter, sending the rent back to the wallet. Built with **Anchor 1.2.2** and **Rust**, tested with **LiteSVM**, deployed to **devnet**, and used from a small **React + Vite** front end with a **Codama**-generated client and **@solana/kit**.

![Demo: connecting Phantom on devnet, creating a profile, adding and removing links and editing the bio while the account size and rent change live](docs/demo.gif)

**Full video tutorial on YouTube (24 min):** https://youtu.be/l-xygSdHfdg

---

## What it does

| Instruction      | What happens on-chain |
|------------------|-----------------------|
| `create_profile` | Creates the profile at a PDA derived from the owner's wallet, sized to the real name and bio. The owner pays the rent deposit. |
| `add_link`       | Grows the account by the exact size of the new link. The extra rent moves from the owner's wallet to the account. |
| `remove_link`    | Removes a link by index and shrinks the account. The rent that's no longer needed goes back to the owner. |
| `update_bio`     | Changes the bio and resizes the account up or down to match it. |

Program ID on devnet: `FS21VGFxtuUmSUSL1SQeAhDMe8SXjpr2hHu8yKSTHmPt`

## How the account grows and shrinks

There's no `InitSpace` and no `max_len` here: nothing reserves the worst case up front. The space is calculated from the real content. Every `String` and `Vec` is stored as a 4-byte length followed by its bytes:

```rust
#[account]
pub struct Profile {
    pub owner: Pubkey,
    pub bump: u8,
    pub name: String,
    pub bio: String,
    pub links: Vec<Link>,
}

impl Profile {
    // discriminator + owner + bump + the 4-byte length of name, bio and links
    pub const BASE_SPACE: usize = 8 + 32 + 1 + 4 + 4 + 4;

    pub fn space(name: &str, bio: &str) -> usize {
        Self::BASE_SPACE + name.len() + bio.len()
    }
}

impl Link {
    pub fn space(label: &str, url: &str) -> usize {
        4 + label.len() + 4 + url.len()
    }
}
```

Adding a link resizes the account in the same instruction with Anchor's `realloc` constraint:

```rust
#[account(
    mut,
    seeds = [PROFILE_SEED, owner.key().as_ref()],
    bump = profile.bump,
    has_one = owner,
    constraint = profile.links.len() < MAX_LINKS @ ProfileError::TooManyLinks,
    realloc = profile.to_account_info().data_len() + Link::space(&label, &url),
    realloc::payer = owner,
    realloc::zero = false
)]
pub profile: Account<'info, Profile>,
```

- **Growing:** Anchor transfers the extra rent from `realloc::payer` to the account through the System Program, so `system_program` is part of the accounts.
- **Shrinking:** `remove_link` and a shorter `update_bio` use the same constraint with a smaller size, and the lamports above the new rent-exempt minimum go back to the owner.
- **`realloc::zero = false`:** this flag says whether the new bytes are cleared first. The program writes over them right away, so `false` is fine.
- **Runtime limits:** an account can grow at most 10 KiB per instruction and 10 MiB in total. The program's own limits keep a profile far below that.

## Limits and error handling

- `has_one = owner` and the `seeds` constraint on every instruction that changes a profile: only the wallet that created it can edit it.
- Custom errors with `require!` and constraints: name over 32 bytes, bio over 160 bytes, label over 24 bytes, URL over 120 bytes, more than 8 links, and an index that doesn't exist.
- One profile per wallet: the PDA is derived only from the owner, so a second `create_profile` fails.

## Tests (LiteSVM, in Rust)

The tests run the compiled program inside a fast in-process Solana runtime and check every size in bytes and every lamport of rent:

- `the_account_grows_and_shrinks_with_its_content`: create, add two links, grow and shrink the bio, remove a link, checking the account size, the rent in the account and the owner's balance after each step
- `a_ninth_link_fails`: the account size stays the same
- `a_url_over_the_limit_fails`
- `bob_cannot_edit_alices_profile`: an attack from another wallet, which must fail
- `removing_a_missing_link_fails`
- `one_profile_per_wallet`

## Project structure

```
programs/solana_profile/
  src/
    lib.rs                   # program entry point and instructions
    constants.rs             # PROFILE_SEED and the size limits
    error.rs                 # custom errors
    state/profile.rs         # the Profile account, Link, and their space functions
    instructions/            # create_profile, add_link, remove_link, update_bio
  tests/test_solana_profile.rs  # LiteSVM tests
app/                         # React + Vite front end
  src/generated/             # client generated from the IDL with Codama
  src/profile.ts             # RPC calls and transactions with @solana/kit
  src/ProfileCard.tsx        # the profile card, with the account size and rent
```

## Running it

### Requirements

- Rust (the toolchain is pinned to 1.89.0 in `rust-toolchain.toml`)
- Solana CLI 3.x (Agave) and Anchor CLI 1.2.2 (via `avm`)
- Node.js 24 and npm
- A wallet such as Phantom, set to devnet

### Program

```bash
anchor build
anchor test          # runs the LiteSVM tests (cargo test)
```

To deploy your own copy, use your own program ID:

```bash
anchor keys sync     # writes your program keypair's address into lib.rs and Anchor.toml
anchor build
solana airdrop 2 --url devnet
anchor deploy        # the cluster is set to devnet in Anchor.toml
```

### Front end

```bash
cd app
npm install
npx codama run js    # regenerates the client from target/idl/solana_profile.json
npm run dev
```

Open the local URL, connect your wallet on devnet, and create a profile. The RPC endpoint defaults to `https://api.devnet.solana.com` and can be changed with `VITE_RPC_URL`.

---

Made by Fernando Santos · [YouTube tutorial](https://youtu.be/l-xygSdHfdg) · [LinkedIn](https://www.linkedin.com/in/fernando-blockchain)
