import { useCallback, useEffect, useState } from "react";
import type { Address, Signature } from "@solana/kit";
import { useWalletAccountTransactionSendingSigner } from "@solana/react";
import type { UiWalletAccount } from "@wallet-standard/react";
import { addLink, createProfile, loadProfile, removeLink, updateBio } from "./profile";

type Loaded = Awaited<ReturnType<typeof loadProfile>>;

export function ProfileCard({ account }: { account: UiWalletAccount }) {
  const signer = useWalletAccountTransactionSendingSigner(account, "solana:devnet");
  const owner = account.address as Address;

  const [profile, setProfile] = useState<Loaded | undefined>(undefined);
  const [name, setName] = useState("");
  const [bio, setBio] = useState("");
  const [label, setLabel] = useState("");
  const [url, setUrl] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    const loaded = await loadProfile(owner);
    setProfile(loaded);
    if (loaded) setBio(loaded.bio);
  }, [owner]);

  useEffect(() => {
    refresh().catch((e) => setError(String(e)));
  }, [refresh]);

  async function run(action: () => Promise<Signature>) {
    setBusy(true);
    setError(null);
    try {
      await action();
      await refresh();
      return true;
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
      return false;
    } finally {
      setBusy(false);
    }
  }

  const errorLine = error && <p className="error">{error}</p>;

  if (profile === undefined) return <p className="hint">Loading…</p>;

  if (profile === null) {
    return (
      <form
        className="card stack"
        onSubmit={(e) => {
          e.preventDefault();
          run(() => createProfile(signer, name.trim(), bio.trim()));
        }}
      >
        <h2 className="label">Create your profile</h2>
        <input placeholder="Name" value={name} onChange={(e) => setName(e.target.value)} />
        <input placeholder="Bio" value={bio} onChange={(e) => setBio(e.target.value)} />
        <button className="primary" disabled={busy || !name.trim()}>
          Create profile
        </button>
        {errorLine}
      </form>
    );
  }

  return (
    <section className="card stack">
      <div>
        <h2 className="name">{profile.name}</h2>
        <p className="bio">{profile.bio}</p>
      </div>

      <ul className="links">
        {profile.links.map((link, i) => (
          <li key={`${i}-${link.url}`}>
            <a href={link.url} target="_blank" rel="noreferrer">
              {link.label}
            </a>
            <button
              aria-label={`Remove ${link.label}`}
              disabled={busy}
              onClick={() => run(() => removeLink(signer, i))}
            >
              ✕
            </button>
          </li>
        ))}
      </ul>

      <form
        className="row"
        onSubmit={async (e) => {
          e.preventDefault();
          if (await run(() => addLink(signer, label.trim(), url.trim()))) {
            setLabel("");
            setUrl("");
          }
        }}
      >
        <input placeholder="Label" value={label} onChange={(e) => setLabel(e.target.value)} />
        <input placeholder="https://" value={url} onChange={(e) => setUrl(e.target.value)} />
        <button className="primary" disabled={busy || !label.trim() || !url.trim()}>
          Add link
        </button>
      </form>

      <form
        className="row"
        onSubmit={(e) => {
          e.preventDefault();
          run(() => updateBio(signer, bio.trim()));
        }}
      >
        <input placeholder="Bio" value={bio} onChange={(e) => setBio(e.target.value)} />
        <button disabled={busy || bio.trim() === profile.bio}>Save bio</button>
      </form>

      {errorLine}

      <p className="size">
        Account size <strong>{profile.size} bytes</strong>
        <span>·</span>
        Rent <strong>{profile.rentSol.toFixed(6)} SOL</strong>
      </p>
    </section>
  );
}
