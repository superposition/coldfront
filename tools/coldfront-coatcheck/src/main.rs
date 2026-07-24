use coatcheck::{ArgType, Catalog, ControlKind, Story, StoryKind};
use coldfront_ui::{
    STYLES,
    atoms::{ActionTone, action_link, eyebrow, signal_chip, wordmark},
    molecules::{dispatch_item, signal_card},
    organisms::{command_header, hero_transmission},
    tokens,
};
use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt},
    router::{Router, Slot, layout, page, route},
    runtime::{Event, RouterBuilderShardExt, shard},
    view::{component, view},
};

const EMPTY_ARGS: &[ArgType] = &[];
const EYEBROW_ARGS: &[ArgType] = &[ArgType {
    name: "label",
    type_name: "String",
    control: ControlKind::Text,
    default_value: "Field transmission 001",
    description: "Short operational copy rendered after the // marker.",
    options: &[],
}];
const SIGNAL_CHIP_ARGS: &[ArgType] = &[ArgType {
    name: "label",
    type_name: "String",
    control: ControlKind::Text,
    default_value: "Transmission open",
    description: "Live status copy. Keep it terse enough to scan.",
    options: &[],
}];
const ACTION_LINK_ARGS: &[ArgType] = &[
    ArgType {
        name: "label",
        type_name: "String",
        control: ControlKind::Text,
        default_value: "Enter briefing",
        description: "Visible action copy.",
        options: &[],
    },
    ArgType {
        name: "tone",
        type_name: "ActionTone",
        control: ControlKind::Choice,
        default_value: "Primary",
        description: "Visual hierarchy, not behavior.",
        options: &["Primary", "Quiet"],
    },
    ArgType {
        name: "href",
        type_name: "String",
        control: ControlKind::ReadOnly,
        default_value: "#",
        description: "Destination used by the story harness.",
        options: &[],
    },
];
const SIGNAL_CARD_ARGS: &[ArgType] = &[
    ArgType {
        name: "label",
        type_name: "String",
        control: ControlKind::Text,
        default_value: "Visibility",
        description: "Name of the measured condition.",
        options: &[],
    },
    ArgType {
        name: "value",
        type_name: "String",
        control: ControlKind::Text,
        default_value: "04%",
        description: "The dominant reading.",
        options: &[],
    },
    ArgType {
        name: "detail",
        type_name: "String",
        control: ControlKind::Text,
        default_value: "Whiteout protocol remains in effect.",
        description: "One line of context for the reading.",
        options: &[],
    },
];
const DISPATCH_ARGS: &[ArgType] = &[
    ArgType {
        name: "code",
        type_name: "String",
        control: ControlKind::Text,
        default_value: "01 / WORLD",
        description: "Archive index and category.",
        options: &[],
    },
    ArgType {
        name: "title",
        type_name: "String",
        control: ControlKind::Text,
        default_value: "The front is moving",
        description: "Dispatch headline.",
        options: &[],
    },
    ArgType {
        name: "summary",
        type_name: "String",
        control: ControlKind::Text,
        default_value: "The first field notes define the pressure.",
        description: "A short explanation beneath the headline.",
        options: &[],
    },
];

const STORIES: &[Story] = &[
    Story {
        id: "wordmark",
        title: "Wordmark",
        tier: "Atoms",
        kind: StoryKind::State,
        description: "Compact Cold Front identity for navigation and sign-off.",
        source: "crates/coldfront-ui/src/atoms.rs",
        args: EMPTY_ARGS,
    },
    Story {
        id: "eyebrow",
        title: "Eyebrow",
        tier: "Atoms",
        kind: StoryKind::Playground,
        description: "Operational section label with a fixed signal marker.",
        source: "crates/coldfront-ui/src/atoms.rs",
        args: EYEBROW_ARGS,
    },
    Story {
        id: "signal-chip",
        title: "Signal chip",
        tier: "Atoms",
        kind: StoryKind::Playground,
        description: "A concise, non-interactive live status.",
        source: "crates/coldfront-ui/src/atoms.rs",
        args: SIGNAL_CHIP_ARGS,
    },
    Story {
        id: "action-link",
        title: "Action link",
        tier: "Atoms",
        kind: StoryKind::Playground,
        description: "A navigational action with explicit visual hierarchy.",
        source: "crates/coldfront-ui/src/atoms.rs",
        args: ACTION_LINK_ARGS,
    },
    Story {
        id: "signal-card",
        title: "Signal card",
        tier: "Molecules",
        kind: StoryKind::Playground,
        description: "A compact unit of world-state telemetry.",
        source: "crates/coldfront-ui/src/molecules.rs",
        args: SIGNAL_CARD_ARGS,
    },
    Story {
        id: "dispatch-item",
        title: "Dispatch item",
        tier: "Molecules",
        kind: StoryKind::Playground,
        description: "An editorial row for news, lore, or development notes.",
        source: "crates/coldfront-ui/src/molecules.rs",
        args: DISPATCH_ARGS,
    },
    Story {
        id: "command-header",
        title: "Command header",
        tier: "Organisms",
        kind: StoryKind::Scene,
        description: "Global identity, navigation, and transmission state.",
        source: "crates/coldfront-ui/src/organisms.rs",
        args: EMPTY_ARGS,
    },
    Story {
        id: "color-tokens",
        title: "Color tokens",
        tier: "Foundations",
        kind: StoryKind::Documentation,
        description: "The complete Cold Front color contract.",
        source: "crates/coldfront-ui/src/tokens.rs",
        args: EMPTY_ARGS,
    },
    Story {
        id: "type-spacing-tokens",
        title: "Typography and spacing",
        tier: "Foundations",
        kind: StoryKind::Documentation,
        description: "Type roles and the shared spacing rhythm.",
        source: "crates/coldfront-ui/src/tokens.rs",
        args: EMPTY_ARGS,
    },
    Story {
        id: "shape-motion-tokens",
        title: "Shape, shadow, and motion",
        tier: "Foundations",
        kind: StoryKind::Documentation,
        description: "Corner, elevation, focus, and timing contracts.",
        source: "crates/coldfront-ui/src/tokens.rs",
        args: EMPTY_ARGS,
    },
    Story {
        id: "action-link-matrix",
        title: "Action link matrix",
        tier: "Atoms",
        kind: StoryKind::Matrix,
        description: "All action hierarchy variants rendered together.",
        source: "crates/coldfront-ui/src/atoms.rs",
        args: EMPTY_ARGS,
    },
    Story {
        id: "signal-card-matrix",
        title: "Signal card matrix",
        tier: "Molecules",
        kind: StoryKind::Matrix,
        description: "Nominal, warning, and lost-signal states together.",
        source: "crates/coldfront-ui/src/molecules.rs",
        args: EMPTY_ARGS,
    },
    Story {
        id: "hero-transmission-scene",
        title: "Hero transmission scene",
        tier: "Organisms",
        kind: StoryKind::Scene,
        description: "The full first-contact composition in responsive scenes.",
        source: "crates/coldfront-ui/src/organisms.rs",
        args: EMPTY_ARGS,
    },
];
const CATALOG: Catalog = Catalog::new("Cold Front", STORIES);

#[tokio::main]
async fn main() {
    CATALOG
        .validate()
        .expect("Cold Front story catalog is valid");

    let router = Router::builder()
        .layout(root_layout)
        .page(workbench)
        .route(health)
        .shard(eyebrow_preview)
        .shard(signal_chip_preview)
        .shard(action_link_preview)
        .shard(signal_card_preview)
        .shard(dispatch_item_preview)
        .assets(AssetBundle::load().unwrap())
        .build();

    topcoat::start(router).await.unwrap();
}

#[layout("/")]
async fn root_layout(slot: Slot<'_>) -> Result {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <meta
                    name="description"
                    content="Coatcheck — a live component workbench for Topcoat."
                >
                <title>"Coatcheck / Cold Front"</title>
                topcoat::dev::script()
                topcoat::runtime::script()
                <link rel="stylesheet" href=(STYLES)>
            </head>
            <body class="cc-site">(slot.await?)</body>
        </html>
    }
}

/// Topcoat 0.4 signals are lexical to one `view!` tree. Keeping the workbench
/// chrome here lets the sidebar, canvas, toolbar, and inspector share state
/// without a JavaScript manager bundle.
#[allow(clippy::too_many_lines)]
#[page("/")]
async fn workbench() -> Result {
    view! {
        signal active_story = "action-link".to_owned();
        signal viewport = "wide".to_owned();
        signal surface = "ink".to_owned();
        signal panel = "controls".to_owned();
        signal eyebrow_label = "Field transmission 001".to_owned();
        signal chip_label = "Transmission open".to_owned();
        signal action_label = "Enter briefing".to_owned();
        signal action_quiet = false;
        signal card_label = "Visibility".to_owned();
        signal card_value = "04%".to_owned();
        signal card_detail = "Whiteout protocol remains in effect.".to_owned();
        signal dispatch_code = "01 / WORLD".to_owned();
        signal dispatch_title = "The front is moving".to_owned();
        signal dispatch_summary = "The first field notes define the pressure.".to_owned();

        <div class="cc-workbench">
            <aside class="cc-manager">
                <header class="cc-manager__head">
                    <div class="cc-hat-mark" aria-hidden="true">
                        <span></span>
                        <i></i>
                    </div>
                    <div>
                        <strong>"COATCHECK"</strong>
                        <span>"Component fitting for Topcoat"</span>
                    </div>
                </header>

                <label class="cc-search">
                    <span class="cc-visually-hidden">"Search stories"</span>
                    <span aria-hidden="true">"⌕"</span>
                    <input type="search" placeholder="Search stories" disabled="">
                    <kbd>"⌘ K"</kbd>
                </label>

                <nav class="cc-story-tree" aria-label="Stories">
                    <p>"FOUNDATIONS"</p>
                    <button
                        type="button"
                        :class=$(if active_story.get() == "color-tokens" {
                            "cc-story-link is-active"
                        } else {
                            "cc-story-link"
                        })
                        @click=$(|_e| active_story.set("color-tokens".to_owned()))
                    >
                        <span>"F"</span>
                        "Color tokens"
                    </button>
                    <button
                        type="button"
                        :class=$(if active_story.get() == "type-spacing-tokens" {
                            "cc-story-link is-active"
                        } else {
                            "cc-story-link"
                        })
                        @click=$(|_e| active_story.set("type-spacing-tokens".to_owned()))
                    >
                        <span>"F"</span>
                        "Type + spacing"
                    </button>
                    <button
                        type="button"
                        :class=$(if active_story.get() == "shape-motion-tokens" {
                            "cc-story-link is-active"
                        } else {
                            "cc-story-link"
                        })
                        @click=$(|_e| active_story.set("shape-motion-tokens".to_owned()))
                    >
                        <span>"F"</span>
                        "Shape + motion"
                    </button>

                    <p>"ATOMS"</p>
                    <button
                        type="button"
                        :class=$(if active_story.get() == "wordmark" {
                            "cc-story-link is-active"
                        } else {
                            "cc-story-link"
                        })
                        @click=$(|_e| active_story.set("wordmark".to_owned()))
                    >
                        <span>"A"</span>
                        "Wordmark"
                    </button>
                    <button
                        type="button"
                        :class=$(if active_story.get() == "eyebrow" {
                            "cc-story-link is-active"
                        } else {
                            "cc-story-link"
                        })
                        @click=$(|_e| active_story.set("eyebrow".to_owned()))
                    >
                        <span>"A"</span>
                        "Eyebrow"
                    </button>
                    <button
                        type="button"
                        :class=$(if active_story.get() == "signal-chip" {
                            "cc-story-link is-active"
                        } else {
                            "cc-story-link"
                        })
                        @click=$(|_e| active_story.set("signal-chip".to_owned()))
                    >
                        <span>"A"</span>
                        "Signal chip"
                    </button>
                    <button
                        type="button"
                        :class=$(if active_story.get() == "action-link" {
                            "cc-story-link is-active"
                        } else {
                            "cc-story-link"
                        })
                        @click=$(|_e| active_story.set("action-link".to_owned()))
                    >
                        <span>"A"</span>
                        "Action link"
                    </button>
                    <button
                        type="button"
                        :class=$(if active_story.get() == "action-link-matrix" {
                            "cc-story-link is-active"
                        } else {
                            "cc-story-link"
                        })
                        @click=$(|_e| active_story.set("action-link-matrix".to_owned()))
                    >
                        <span>"A"</span>
                        "Action matrix"
                    </button>

                    <p>"MOLECULES"</p>
                    <button
                        type="button"
                        :class=$(if active_story.get() == "signal-card" {
                            "cc-story-link is-active"
                        } else {
                            "cc-story-link"
                        })
                        @click=$(|_e| active_story.set("signal-card".to_owned()))
                    >
                        <span>"M"</span>
                        "Signal card"
                    </button>
                    <button
                        type="button"
                        :class=$(if active_story.get() == "dispatch-item" {
                            "cc-story-link is-active"
                        } else {
                            "cc-story-link"
                        })
                        @click=$(|_e| active_story.set("dispatch-item".to_owned()))
                    >
                        <span>"M"</span>
                        "Dispatch item"
                    </button>
                    <button
                        type="button"
                        :class=$(if active_story.get() == "signal-card-matrix" {
                            "cc-story-link is-active"
                        } else {
                            "cc-story-link"
                        })
                        @click=$(|_e| active_story.set("signal-card-matrix".to_owned()))
                    >
                        <span>"M"</span>
                        "Signal matrix"
                    </button>

                    <p>"ORGANISMS"</p>
                    <button
                        type="button"
                        :class=$(if active_story.get() == "command-header" {
                            "cc-story-link is-active"
                        } else {
                            "cc-story-link"
                        })
                        @click=$(|_e| active_story.set("command-header".to_owned()))
                    >
                        <span>"O"</span>
                        "Command header"
                    </button>
                    <button
                        type="button"
                        :class=$(if active_story.get() == "hero-transmission-scene" {
                            "cc-story-link is-active"
                        } else {
                            "cc-story-link"
                        })
                        @click=$(|_e| active_story.set("hero-transmission-scene".to_owned()))
                    >
                        <span>"O"</span>
                        "Hero scene"
                    </button>
                </nav>

                <footer class="cc-manager__foot">
                    <span class="cc-live-dot"></span>
                    <span>(format!("{} stories / live", CATALOG.len()))</span>
                </footer>
            </aside>

            <main class="cc-workspace">
                <header class="cc-workspace__bar">
                    <div class="cc-breadcrumb">
                        <span>"Cold Front"</span>
                        <i>"/"</i>
                        <span>
                            $(if active_story.get() == "wordmark" {
                                "Wordmark"
                            } else if active_story.get() == "eyebrow" {
                                "Eyebrow"
                            } else if active_story.get() == "signal-chip" {
                                "Signal chip"
                            } else if active_story.get() == "action-link" {
                                "Action link"
                            } else if active_story.get() == "signal-card" {
                                "Signal card"
                            } else if active_story.get() == "dispatch-item" {
                                "Dispatch item"
                            } else if active_story.get() == "command-header" {
                                "Command header"
                            } else if active_story.get() == "color-tokens" {
                                "Color tokens"
                            } else if active_story.get() == "type-spacing-tokens" {
                                "Typography and spacing"
                            } else if active_story.get() == "shape-motion-tokens" {
                                "Shape, shadow, and motion"
                            } else if active_story.get() == "action-link-matrix" {
                                "Action link matrix"
                            } else if active_story.get() == "signal-card-matrix" {
                                "Signal card matrix"
                            } else {
                                "Hero transmission scene"
                            })
                        </span>
                    </div>
                    <div class="cc-no-reload">
                        <span></span>
                        "Live args · no page reload"
                    </div>
                </header>

                <div class="cc-toolbar" aria-label="Canvas controls">
                    <div class="cc-toolbar__group">
                        <span>"VIEWPORT"</span>
                        <button
                            type="button"
                            :aria-pressed=$(viewport.get() == "wide")
                            @click=$(|_e| viewport.set("wide".to_owned()))
                        >"Wide · 1280"</button>
                        <button
                            type="button"
                            :aria-pressed=$(viewport.get() == "tablet")
                            @click=$(|_e| viewport.set("tablet".to_owned()))
                        >"Tablet · 768"</button>
                        <button
                            type="button"
                            :aria-pressed=$(viewport.get() == "mobile")
                            @click=$(|_e| viewport.set("mobile".to_owned()))
                        >"Mobile · 393"</button>
                    </div>
                    <div class="cc-toolbar__group">
                        <span>"SURFACE"</span>
                        <button
                            type="button"
                            :aria-pressed=$(surface.get() == "ink")
                            @click=$(|_e| surface.set("ink".to_owned()))
                        >"Ink"</button>
                        <button
                            type="button"
                            :aria-pressed=$(surface.get() == "ice")
                            @click=$(|_e| surface.set("ice".to_owned()))
                        >"Ice"</button>
                        <button
                            type="button"
                            :aria-pressed=$(surface.get() == "grid")
                            @click=$(|_e| surface.set("grid".to_owned()))
                        >"Grid"</button>
                    </div>
                </div>

                <section class="cc-canvas" aria-label="Story canvas">
                    <div
                        :class=$(if viewport.get() == "mobile" {
                            "cc-preview-frame cc-preview-frame--mobile"
                        } else if viewport.get() == "tablet" {
                            "cc-preview-frame cc-preview-frame--tablet"
                        } else {
                            "cc-preview-frame cc-preview-frame--wide"
                        })
                    >
                        <div
                            :class=$(if surface.get() == "ice" {
                                "cc-preview-stage cc-preview-stage--ice"
                            } else if surface.get() == "grid" {
                                "cc-preview-stage cc-preview-stage--grid"
                            } else {
                                "cc-preview-stage cc-preview-stage--ink"
                            })
                        >
                            <div
                                class="cc-preview-center"
                                :hidden=$(active_story.get() != "wordmark")
                            >
                                wordmark()
                            </div>
                            <div
                                class="cc-preview-center"
                                :hidden=$(active_story.get() != "eyebrow")
                            >
                                eyebrow_preview(label: $(eyebrow_label.get()))
                            </div>
                            <div
                                class="cc-preview-center"
                                :hidden=$(active_story.get() != "signal-chip")
                            >
                                signal_chip_preview(label: $(chip_label.get()))
                            </div>
                            <div
                                class="cc-preview-center"
                                :hidden=$(active_story.get() != "action-link")
                            >
                                action_link_preview(
                                    label: $(action_label.get()),
                                    quiet: $(action_quiet.get()),
                                )
                            </div>
                            <div
                                class="cc-preview-center cc-preview-center--card"
                                :hidden=$(active_story.get() != "signal-card")
                            >
                                signal_card_preview(
                                    label: $(card_label.get()),
                                    value: $(card_value.get()),
                                    detail: $(card_detail.get()),
                                )
                            </div>
                            <div
                                class="cc-preview-center cc-preview-center--dispatch"
                                :hidden=$(active_story.get() != "dispatch-item")
                            >
                                dispatch_item_preview(
                                    code: $(dispatch_code.get()),
                                    title: $(dispatch_title.get()),
                                    summary: $(dispatch_summary.get()),
                                )
                            </div>
                            <div
                                class="cc-preview-organism"
                                :hidden=$(active_story.get() != "command-header")
                            >
                                command_header()
                            </div>
                            <div
                                class="cc-preview-tokens"
                                :hidden=$(active_story.get() != "color-tokens")
                            >
                                color_tokens_story()
                            </div>
                            <div
                                class="cc-preview-tokens"
                                :hidden=$(active_story.get() != "type-spacing-tokens")
                            >
                                type_spacing_tokens_story()
                            </div>
                            <div
                                class="cc-preview-tokens"
                                :hidden=$(active_story.get() != "shape-motion-tokens")
                            >
                                shape_motion_tokens_story()
                            </div>
                            <div
                                class="cc-preview-center cc-preview-center--matrix"
                                :hidden=$(active_story.get() != "action-link-matrix")
                            >
                                action_link_matrix_story()
                            </div>
                            <div
                                class="cc-preview-center cc-preview-center--matrix"
                                :hidden=$(active_story.get() != "signal-card-matrix")
                            >
                                signal_card_matrix_story()
                            </div>
                            <div
                                class="cc-preview-scene"
                                :hidden=$(active_story.get() != "hero-transmission-scene")
                            >
                                hero_transmission()
                            </div>
                        </div>
                        <span class="cc-preview-size">
                            $(if viewport.get() == "mobile" {
                                "393 px"
                            } else if viewport.get() == "tablet" {
                                "768 px"
                            } else {
                                "fluid / max 1280 px"
                            })
                        </span>
                    </div>
                </section>

                <section class="cc-inspector">
                    <header class="cc-inspector__tabs">
                        <button
                            type="button"
                            :aria-selected=$(panel.get() == "controls")
                            @click=$(|_e| panel.set("controls".to_owned()))
                        >"Controls"</button>
                        <button
                            type="button"
                            :aria-selected=$(panel.get() == "contract")
                            @click=$(|_e| panel.set("contract".to_owned()))
                        >"Props contract"</button>
                        <button
                            type="button"
                            :aria-selected=$(panel.get() == "scenes")
                            @click=$(|_e| panel.set("scenes".to_owned()))
                        >"Scenes"</button>
                        <button
                            class="cc-reset"
                            type="button"
                            @click=$(|_e| {
                                eyebrow_label.set("Field transmission 001".to_owned());
                                chip_label.set("Transmission open".to_owned());
                                action_label.set("Enter briefing".to_owned());
                                action_quiet.set(false);
                                card_label.set("Visibility".to_owned());
                                card_value.set("04%".to_owned());
                                card_detail.set("Whiteout protocol remains in effect.".to_owned());
                                dispatch_code.set("01 / WORLD".to_owned());
                                dispatch_title.set("The front is moving".to_owned());
                                dispatch_summary.set("The first field notes define the pressure.".to_owned());
                            })
                        >"Reset args"</button>
                    </header>

                    <div
                        class="cc-inspector__body"
                        :hidden=$(panel.get() != "controls")
                    >
                        <div
                            class="cc-empty-control"
                            :hidden=$(if active_story.get() == "eyebrow" {
                                true
                            } else if active_story.get() == "signal-chip" {
                                true
                            } else if active_story.get() == "action-link" {
                                true
                            } else if active_story.get() == "signal-card" {
                                true
                            } else {
                                active_story.get() == "dispatch-item"
                            })
                        >
                            <strong>"No editable props"</strong>
                            <p>"Use viewport and surface controls to stress this story."</p>
                        </div>
                        <div
                            class="cc-control-grid"
                            :hidden=$(active_story.get() != "eyebrow")
                        >
                            control_text(
                                name: "label",
                                type_name: "String",
                                description: "Short operational copy.",
                                value: $(eyebrow_label.get()),
                                on_input: $(|e: Event| eyebrow_label.set(e.target.value)),
                            )
                        </div>
                        <div
                            class="cc-control-grid"
                            :hidden=$(active_story.get() != "signal-chip")
                        >
                            control_text(
                                name: "label",
                                type_name: "String",
                                description: "Live status copy.",
                                value: $(chip_label.get()),
                                on_input: $(|e: Event| chip_label.set(e.target.value)),
                            )
                        </div>
                        <div
                            class="cc-control-grid"
                            :hidden=$(active_story.get() != "action-link")
                        >
                            control_text(
                                name: "label",
                                type_name: "String",
                                description: "Visible action copy.",
                                value: $(action_label.get()),
                                on_input: $(|e: Event| action_label.set(e.target.value)),
                            )
                            <div class="cc-control-row">
                                <div>
                                    <strong>"tone"</strong>
                                    <code>"ActionTone"</code>
                                    <p>"Visual hierarchy, not behavior."</p>
                                </div>
                                <div class="cc-segmented">
                                    <button
                                        type="button"
                                        :aria-pressed=$(!action_quiet.get())
                                        @click=$(|_e| action_quiet.set(false))
                                    >"Primary"</button>
                                    <button
                                        type="button"
                                        :aria-pressed=$(action_quiet.get())
                                        @click=$(|_e| action_quiet.set(true))
                                    >"Quiet"</button>
                                </div>
                            </div>
                        </div>
                        <div
                            class="cc-control-grid"
                            :hidden=$(active_story.get() != "signal-card")
                        >
                            control_text(
                                name: "label",
                                type_name: "String",
                                description: "Name of the measured condition.",
                                value: $(card_label.get()),
                                on_input: $(|e: Event| card_label.set(e.target.value)),
                            )
                            control_text(
                                name: "value",
                                type_name: "String",
                                description: "The dominant reading.",
                                value: $(card_value.get()),
                                on_input: $(|e: Event| card_value.set(e.target.value)),
                            )
                            control_text(
                                name: "detail",
                                type_name: "String",
                                description: "One line of context.",
                                value: $(card_detail.get()),
                                on_input: $(|e: Event| card_detail.set(e.target.value)),
                            )
                        </div>
                        <div
                            class="cc-control-grid"
                            :hidden=$(active_story.get() != "dispatch-item")
                        >
                            control_text(
                                name: "code",
                                type_name: "String",
                                description: "Archive index and category.",
                                value: $(dispatch_code.get()),
                                on_input: $(|e: Event| dispatch_code.set(e.target.value)),
                            )
                            control_text(
                                name: "title",
                                type_name: "String",
                                description: "Dispatch headline.",
                                value: $(dispatch_title.get()),
                                on_input: $(|e: Event| dispatch_title.set(e.target.value)),
                            )
                            control_text(
                                name: "summary",
                                type_name: "String",
                                description: "Short explanatory copy.",
                                value: $(dispatch_summary.get()),
                                on_input: $(|e: Event| dispatch_summary.set(e.target.value)),
                            )
                        </div>
                    </div>

                    <div
                        class="cc-inspector__body"
                        :hidden=$(panel.get() != "contract")
                    >
                        <div :hidden=$(active_story.get() != "wordmark")>
                            arg_contract(story: STORIES[0])
                        </div>
                        <div :hidden=$(active_story.get() != "eyebrow")>
                            arg_contract(story: STORIES[1])
                        </div>
                        <div :hidden=$(active_story.get() != "signal-chip")>
                            arg_contract(story: STORIES[2])
                        </div>
                        <div :hidden=$(active_story.get() != "action-link")>
                            arg_contract(story: STORIES[3])
                        </div>
                        <div :hidden=$(active_story.get() != "signal-card")>
                            arg_contract(story: STORIES[4])
                        </div>
                        <div :hidden=$(active_story.get() != "dispatch-item")>
                            arg_contract(story: STORIES[5])
                        </div>
                        <div :hidden=$(active_story.get() != "command-header")>
                            arg_contract(story: STORIES[6])
                        </div>
                        <div :hidden=$(active_story.get() != "color-tokens")>
                            arg_contract(story: STORIES[7])
                        </div>
                        <div :hidden=$(active_story.get() != "type-spacing-tokens")>
                            arg_contract(story: STORIES[8])
                        </div>
                        <div :hidden=$(active_story.get() != "shape-motion-tokens")>
                            arg_contract(story: STORIES[9])
                        </div>
                        <div :hidden=$(active_story.get() != "action-link-matrix")>
                            arg_contract(story: STORIES[10])
                        </div>
                        <div :hidden=$(active_story.get() != "signal-card-matrix")>
                            arg_contract(story: STORIES[11])
                        </div>
                        <div :hidden=$(active_story.get() != "hero-transmission-scene")>
                            arg_contract(story: STORIES[12])
                        </div>
                    </div>

                    <div
                        class="cc-inspector__body"
                        :hidden=$(panel.get() != "scenes")
                    >
                        <div class="cc-scene-grid">
                            <button
                                type="button"
                                @click=$(|_e| {
                                    viewport.set("wide".to_owned());
                                    surface.set("ink".to_owned());
                                })
                            >
                                <span class="cc-scene-thumb cc-scene-thumb--wide"></span>
                                <strong>"Command desk"</strong>
                                <small>"1280 / ink"</small>
                            </button>
                            <button
                                type="button"
                                @click=$(|_e| {
                                    viewport.set("tablet".to_owned());
                                    surface.set("grid".to_owned());
                                })
                            >
                                <span class="cc-scene-thumb cc-scene-thumb--tablet"></span>
                                <strong>"Field tablet"</strong>
                                <small>"768 / grid"</small>
                            </button>
                            <button
                                type="button"
                                @click=$(|_e| {
                                    viewport.set("mobile".to_owned());
                                    surface.set("ink".to_owned());
                                })
                            >
                                <span class="cc-scene-thumb cc-scene-thumb--mobile"></span>
                                <strong>"Handset"</strong>
                                <small>"393 / ink"</small>
                            </button>
                            <button
                                type="button"
                                @click=$(|_e| {
                                    viewport.set("wide".to_owned());
                                    surface.set("ice".to_owned());
                                })
                            >
                                <span class="cc-scene-thumb cc-scene-thumb--ice"></span>
                                <strong>"Contrast check"</strong>
                                <small>"1280 / ice"</small>
                            </button>
                        </div>
                    </div>
                </section>
            </main>
        </div>
    }
}

#[component]
async fn color_tokens_story() -> Result {
    view! {
        <section class="cc-token-sheet">
            <header>
                <p>"FOUNDATIONS / COLOR"</p>
                <h2>"Cold Front palette"</h2>
            </header>
            <div class="cc-token-grid">
                for token in tokens::color::ALL {
                    <article class="cc-token-card">
                        <span
                            class="cc-token-swatch"
                            style=(format!("background: var({});", token.name))
                        ></span>
                        <strong>(token.name.trim_start_matches("--cf-"))</strong>
                        <code>(token.value)</code>
                    </article>
                }
            </div>
        </section>
    }
}

#[component]
async fn type_spacing_tokens_story() -> Result {
    view! {
        <section class="cc-token-sheet">
            <header>
                <p>"FOUNDATIONS / TYPE + RHYTHM"</p>
                <h2>"Typography and spacing"</h2>
            </header>
            <div class="cc-type-stack">
                for token in tokens::typography::ALL {
                    <article>
                        <span>(token.name.trim_start_matches("--cf-"))</span>
                        <strong style=(format!("font-family: var({});", token.name))>
                            "Storms remember who crossed them."
                        </strong>
                        <code>(token.value)</code>
                    </article>
                }
            </div>
            <div class="cc-spacing-grid">
                for token in tokens::spacing::ALL {
                    <article>
                        <span style=(format!("width: var({});", token.name))></span>
                        <strong>(token.name.trim_start_matches("--cf-space-"))</strong>
                        <code>(token.value)</code>
                    </article>
                }
            </div>
        </section>
    }
}

#[component]
async fn shape_motion_tokens_story() -> Result {
    view! {
        <section class="cc-token-sheet">
            <header>
                <p>"FOUNDATIONS / FEEL"</p>
                <h2>"Shape, shadow, and motion"</h2>
            </header>
            <div class="cc-token-grid">
                for token in tokens::radius::ALL {
                    <article class="cc-token-card">
                        <span
                            class="cc-token-shape"
                            style=(format!("border-radius: var({});", token.name))
                        ></span>
                        <strong>(token.name.trim_start_matches("--cf-radius-"))</strong>
                        <code>(token.value)</code>
                    </article>
                }
                for token in tokens::shadow::ALL {
                    <article class="cc-token-card">
                        <span
                            class="cc-token-shape"
                            style=(format!("box-shadow: var({});", token.name))
                        ></span>
                        <strong>(token.name.trim_start_matches("--cf-shadow-"))</strong>
                        <code>(token.value)</code>
                    </article>
                }
                for token in tokens::motion::ALL {
                    <article class="cc-token-card cc-token-card--motion">
                        <span></span>
                        <strong>(token.name.trim_start_matches("--cf-"))</strong>
                        <code>(token.value)</code>
                    </article>
                }
            </div>
        </section>
    }
}

#[component]
async fn action_link_matrix_story() -> Result {
    view! {
        <section class="cc-contract-matrix">
            <p>"PLAYGROUND CONTRACT / ACTION TONE"</p>
            <div>
                action_link(href: "#", label: "Enter briefing", tone: ActionTone::Primary)
                action_link(href: "#", label: "Track signal", tone: ActionTone::Quiet)
            </div>
        </section>
    }
}

#[component]
async fn signal_card_matrix_story() -> Result {
    view! {
        <section class="cc-contract-matrix cc-contract-matrix--cards">
            <p>"STATE MATRIX / FIELD CONDITIONS"</p>
            <div>
                signal_card(
                    code: "N–71",
                    label: "Visibility",
                    value: "04%",
                    detail: "Whiteout protocol remains in effect.",
                )
                signal_card(
                    code: "B–09",
                    label: "Carrier",
                    value: "WEAK",
                    detail: "One companion is still moving north.",
                )
                signal_card(
                    code: "X–00",
                    label: "Contact",
                    value: "LOST",
                    detail: "Return to the last marked shelter.",
                )
            </div>
        </section>
    }
}

#[component]
async fn control_text(
    name: &'static str,
    type_name: &'static str,
    description: &'static str,
    value: topcoat::runtime::Expr<String>,
    on_input: topcoat::runtime::Expr<impl topcoat::runtime::EventHandlerFn + Send>,
) -> Result {
    view! {
        <label class="cc-control-row">
            <div>
                <strong>(name)</strong>
                <code>(type_name)</code>
                <p>(description)</p>
            </div>
            <input type="text" :value=(value) @input=(on_input)>
        </label>
    }
}

#[component]
async fn arg_contract(story: Story) -> Result {
    view! {
        <div class="cc-contract">
            <header>
                <div>
                    <p>(story.tier)</p>
                    <h3>(story.title)</h3>
                </div>
                <code>(story.source)</code>
            </header>
            <p class="cc-contract__description">(story.description)</p>
            if story.args.is_empty() {
                <div class="cc-empty-control">
                    <strong>"No public props"</strong>
                    <p>"This component has one intentional default rendering."</p>
                </div>
            } else {
                <table>
                    <thead>
                        <tr>
                            <th>"Prop"</th>
                            <th>"Type"</th>
                            <th>"Control"</th>
                            <th>"Default"</th>
                            <th>"Purpose"</th>
                        </tr>
                    </thead>
                    <tbody>
                        for arg in story.args {
                            <tr>
                                <td><code>(arg.name)</code></td>
                                <td>(arg.type_name)</td>
                                <td>(arg.control.label())</td>
                                <td>(arg.default_value)</td>
                                <td>(arg.description)</td>
                            </tr>
                        }
                    </tbody>
                </table>
            }
        </div>
    }
}

#[shard]
async fn eyebrow_preview(label: String) -> Result {
    view! { eyebrow(label: label) }
}

#[shard]
async fn signal_chip_preview(label: String) -> Result {
    view! { signal_chip(label: label) }
}

#[shard]
async fn action_link_preview(label: String, quiet: bool) -> Result {
    let tone = if quiet {
        ActionTone::Quiet
    } else {
        ActionTone::Primary
    };

    view! { action_link(href: "#", label: label, tone: tone) }
}

#[shard]
async fn signal_card_preview(label: String, value: String, detail: String) -> Result {
    view! {
        signal_card(
            code: "N–71",
            label: label,
            value: value,
            detail: detail,
        )
    }
}

#[shard]
async fn dispatch_item_preview(code: String, title: String, summary: String) -> Result {
    view! {
        dispatch_item(
            code: code,
            title: title,
            summary: summary,
        )
    }
}

#[route(GET "/health")]
async fn health() -> Result<&'static str> {
    Ok("coldfront-coatcheck:ok")
}

#[cfg(test)]
mod tests {
    use super::CATALOG;

    #[test]
    fn cold_front_story_catalog_is_valid() {
        assert_eq!(CATALOG.validate(), Ok(()));
    }
}
