const trigger = document.querySelector("[data-wallet-connect]");
const projectId = document
  .querySelector('meta[name="reown-project-id"]')
  ?.getAttribute("content");

if (trigger) {
  if (!projectId) {
    trigger.disabled = true;
    trigger.textContent = "Wallet credentials required";
    trigger.dataset.state = "unconfigured";
  } else {
    trigger.addEventListener("click", async () => {
      trigger.disabled = true;
      trigger.textContent = "Opening test channel…";

      try {
        const [{ createAppKit }, { WagmiAdapter }, { SolanaAdapter }, networks] =
          await Promise.all([
            import("https://esm.sh/@reown/appkit@1.8.23?bundle"),
            import("https://esm.sh/@reown/appkit-adapter-wagmi@1.8.23?bundle"),
            import("https://esm.sh/@reown/appkit-adapter-solana@1.8.23?bundle"),
            import("https://esm.sh/@reown/appkit@1.8.23/networks?bundle"),
          ]);

        const enabledNetworks = [
          networks.sepolia,
          networks.optimismSepolia,
          networks.solanaDevnet,
        ];
        const modal = createAppKit({
          adapters: [
            new WagmiAdapter({
              projectId,
              networks: [networks.sepolia, networks.optimismSepolia],
            }),
            new SolanaAdapter(),
          ],
          networks: enabledNetworks,
          projectId,
          metadata: {
            name: "Cold Front Staging",
            description: "Fictional espionage field-gear checkout",
            url: window.location.origin,
            icons: [],
          },
          features: {
            analytics: false,
            email: false,
            socials: [],
          },
          enableWalletConnect: true,
          enableInjected: true,
          allowUnsupportedChain: false,
        });

        await modal.open();
        trigger.disabled = false;
        trigger.textContent = "Open testnet wallet";
      } catch {
        trigger.disabled = false;
        trigger.textContent = "Wallet channel unavailable";
        trigger.dataset.state = "error";
      }
    });
  }
}
