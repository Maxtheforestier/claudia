import { useEffect, useState } from "react";
import { usePrivy, useWallets } from "@privy-io/react-auth";
import { hifi } from "@/lib/api";

export function WalletButton() {
  const { login, logout, authenticated, user, ready } = usePrivy();
  const { wallets } = useWallets();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    // Configure HIFI from env at startup (optional; can be set in settings UI)
    (async () => {
      try {
        await hifi.configure({
          base_url: import.meta.env.VITE_HIFI_API_BASE_URL,
          api_key: import.meta.env.VITE_HIFI_API_KEY,
        });
      } catch (_e) {}
    })();
  }, []);

  const ensureHifiUser = async () => {
    if (!user?.id) return;
    try {
      await hifi.createUser({ external_user_id: user.id, email: user.email?.address });
    } catch (_ignore) {}
  };

  const onDeposit = async () => {
    if (!authenticated || !wallets.length) return login();
    setBusy(true); setError(null);
    try {
      await ensureHifiUser();
      const addr = wallets[0].address; // embedded wallet address
      const res = await hifi.initiateOnramp({
        user_id: user!.id,
        amount: "100.00",
        currency: "USD",
        asset: "USDC",
        chain: "base",
        destination_address: addr,
      });
      console.log("Onramp initiated", res);
      alert("Deposit initiated. Check transactions.");
    } catch (e: any) {
      setError(String(e));
    } finally { setBusy(false); }
  };

  const onPayout = async () => {
    if (!authenticated) return login();
    setBusy(true); setError(null);
    try {
      await ensureHifiUser();
      const res = await hifi.initiateOfframp({
        user_id: user!.id,
        amount: "50.00",
        currency: "USD",
        asset: "USDC",
        bank_account_id: undefined,
      });
      console.log("Offramp initiated", res);
      alert("Payout initiated.");
    } catch (e: any) {
      setError(String(e));
    } finally { setBusy(false); }
  };

  if (!ready) return null;

  return (
    <div className="fixed bottom-4 right-4 z-50 flex gap-2">
      {!authenticated ? (
        <button className="px-3 py-2 border rounded" onClick={() => login()}>
          Sign in
        </button>
      ) : (
        <>
          <button className="px-3 py-2 border rounded" onClick={onDeposit} disabled={busy}>
            Deposit USD → USDC
          </button>
          <button className="px-3 py-2 border rounded" onClick={onPayout} disabled={busy}>
            Payout USDC → USD
          </button>
          <button className="px-3 py-2 border rounded" onClick={() => logout()}>
            Logout
          </button>
        </>
      )}
      {error && (
        <div className="absolute bottom-full right-0 mb-2 max-w-xs bg-red-600 text-white text-sm px-3 py-2 rounded">
          {error}
        </div>
      )}
    </div>
  );
}

