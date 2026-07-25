function connectChoices(rootSelector, outputSelector, noun) {
  const root = document.querySelector(rootSelector);
  const output = document.querySelector(outputSelector);

  if (!(root instanceof HTMLElement) || !(output instanceof HTMLOutputElement)) {
    return;
  }

  root.addEventListener("click", (event) => {
    if (!(event.target instanceof Element)) {
      return;
    }

    const button = event.target.closest("[data-coatcheck-choice]");
    if (!(button instanceof HTMLButtonElement) || button.disabled) {
      return;
    }

    const choice = button.dataset.coatcheckChoice;
    if (!choice) {
      return;
    }

    root.dataset.selection = choice;
    output.dataset.selection = choice;
    output.value = `Selected ${noun}: ${choice}`;

    for (const candidate of root.querySelectorAll("[data-coatcheck-choice]")) {
      if (!(candidate instanceof HTMLButtonElement)) {
        continue;
      }

      const selected = candidate.dataset.coatcheckChoice === choice;
      candidate.setAttribute("aria-pressed", String(selected));
      if (!candidate.disabled) {
        candidate.dataset.state = selected ? "selected" : "available";
      }
    }
  });
}

connectChoices(
  '[data-testid="route-option-playground"]',
  '[data-testid="route-selection"]',
  "route"
);
connectChoices(
  '[data-testid="decision-card-playground"]',
  '[data-testid="decision-selection"]',
  "decision"
);
connectChoices(
  '[data-testid="field-choice-scene"]',
  '[data-testid="field-choice-selection"]',
  "route"
);
