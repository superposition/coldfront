const root = document.querySelector("[data-clerk-auth]");
const publishableKey = document
  .querySelector('meta[name="clerk-publishable-key"]')
  ?.getAttribute("content");

function showUnavailable(label) {
  if (!root) return;
  root.dataset.state = "unavailable";
  const status = document.createElement("span");
  status.textContent = label;
  root.replaceChildren(status);
}

function loadScript(src, attributes = {}) {
  return new Promise((resolve, reject) => {
    const script = document.createElement("script");
    script.src = src;
    script.async = true;
    script.crossOrigin = "anonymous";

    for (const [name, value] of Object.entries(attributes)) {
      script.setAttribute(name, value);
    }

    script.addEventListener("load", resolve, { once: true });
    script.addEventListener(
      "error",
      () => reject(new Error("Authentication UI failed to load")),
      { once: true },
    );
    document.head.appendChild(script);
  });
}

async function startClerk() {
  if (!root) return;
  if (!publishableKey) {
    showUnavailable("Channel not configured");
    return;
  }

  const encodedDomain = publishableKey.split("_")[2];
  if (!encodedDomain) {
    showUnavailable("Channel unavailable");
    return;
  }

  const clerkDomain = atob(encodedDomain).slice(0, -1);
  await loadScript(`https://${clerkDomain}/npm/@clerk/ui@1/dist/ui.browser.js`);
  await loadScript(
    `https://${clerkDomain}/npm/@clerk/clerk-js@6/dist/clerk.browser.js`,
    { "data-clerk-publishable-key": publishableKey },
  );
  await window.Clerk.load({
    ui: { ClerkUI: window.__internal_ClerkUICtor },
  });

  let userButton = null;

  function render(user = window.Clerk.user) {
    if (userButton) {
      window.Clerk.unmountUserButton(userButton);
      userButton = null;
    }

    root.replaceChildren();
    root.dataset.state = user ? "signed-in" : "signed-out";

    if (user) {
      userButton = document.createElement("div");
      root.appendChild(userButton);
      window.Clerk.mountUserButton(userButton, {
        showName: true,
        userProfileMode: "modal",
      });
      return;
    }

    const signIn = document.createElement("button");
    signIn.type = "button";
    signIn.textContent = "Agent access";
    signIn.addEventListener("click", () => window.Clerk.openSignIn());
    root.appendChild(signIn);
  }

  render();
  window.Clerk.addListener(({ user }) => render(user), {
    skipInitialEmit: true,
  });
}

startClerk().catch(() => {
  showUnavailable("Channel unavailable");
});
