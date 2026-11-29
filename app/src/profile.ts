import {
  appendTransactionMessageInstruction,
  compileTransaction,
  createSolanaRpc,
  createTransactionMessage,
  getBase58Decoder,
  getBase64EncodedWireTransaction,
  pipe,
  setTransactionMessageFeePayerSigner,
  setTransactionMessageLifetimeUsingBlockhash,
  signAndSendTransactionMessageWithSigners,
  type Address,
  type Instruction,
  type Signature,
  type TransactionSendingSigner,
} from "@solana/kit";
import {
  fetchMaybeProfile,
  findProfilePda,
  getAddLinkInstructionAsync,
  getCreateProfileInstructionAsync,
  getRemoveLinkInstructionAsync,
  getUpdateBioInstructionAsync,
} from "./generated";

export const RPC_URL = import.meta.env.VITE_RPC_URL ?? "https://api.devnet.solana.com";
export const rpc = createSolanaRpc(RPC_URL);

// Builds a transaction with one instruction and simulates it first: if the program
// would reject it, the wallet never opens. Then the wallet signs and sends it,
// and we wait until the network confirms it.
async function send(signer: TransactionSendingSigner, instruction: Instruction) {
  const { value: blockhash } = await rpc.getLatestBlockhash().send();
  const message = pipe(
    createTransactionMessage({ version: 0 }),
    (m) => setTransactionMessageFeePayerSigner(signer, m),
    (m) => setTransactionMessageLifetimeUsingBlockhash(blockhash, m),
    (m) => appendTransactionMessageInstruction(instruction, m),
  );
  const unsigned = getBase64EncodedWireTransaction(compileTransaction(message));
  const { value: simulation } = await rpc
    .simulateTransaction(unsigned, { encoding: "base64", sigVerify: false })
    .send();
  if (simulation.err) throw new Error(errorMessage(simulation.logs));
  const signature = getBase58Decoder().decode(
    await signAndSendTransactionMessageWithSigners(message),
  ) as Signature;
  for (let i = 0; i < 60; i++) {
    const { value } = await rpc.getSignatureStatuses([signature]).send();
    if (value[0]?.err) throw new Error(JSON.stringify(value[0].err));
    if (value[0]?.confirmationStatus === "confirmed") return signature;
    if (value[0]?.confirmationStatus === "finalized") return signature;
    await new Promise((resolve) => setTimeout(resolve, 500));
  }
  throw new Error(`Transaction not confirmed: ${signature}`);
}

// The profile lives at the PDA of this wallet. No account there means no profile yet.
export async function loadProfile(owner: Address) {
  const [address] = await findProfilePda({ owner });
  const account = await fetchMaybeProfile(rpc, address);
  if (!account.exists) return null;
  // space is the length of the account data, in bytes
  const rent = await rpc.getMinimumBalanceForRentExemption(account.space).send();
  return { ...account.data, size: Number(account.space), rentSol: Number(rent) / 1e9 };
}

export async function createProfile(signer: TransactionSendingSigner, name: string, bio: string) {
  return send(signer, await getCreateProfileInstructionAsync({ owner: signer, name, bio }));
}

export async function addLink(signer: TransactionSendingSigner, label: string, url: string) {
  return send(signer, await getAddLinkInstructionAsync({ owner: signer, label, url }));
}

export async function removeLink(signer: TransactionSendingSigner, index: number) {
  return send(signer, await getRemoveLinkInstructionAsync({ owner: signer, index }));
}

export async function updateBio(signer: TransactionSendingSigner, bio: string) {
  return send(signer, await getUpdateBioInstructionAsync({ owner: signer, bio }));
}

// When our program rejects a transaction, Anchor logs "Error Message: URL is too long."
function errorMessage(logs: readonly string[] | null) {
  const line = logs?.find((log) => log.includes("Error Message: "));
  return line ? line.split("Error Message: ")[1].replace(/\.$/, "") : "Transaction failed";
}
