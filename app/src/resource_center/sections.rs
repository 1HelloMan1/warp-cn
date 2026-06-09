use warp_core::context_flag::ContextFlag;
use warp_core::features::FeatureFlag;
use warp_i18n::tr;
use warpui::ViewContext;

use super::{
    ContentItem, ContentSectionData, FeatureItem, FeatureSection, FeatureSectionData,
    ResourceCenterMainView, Section, Tip, TipAction, TipHint,
};

pub fn sections(ctx: &mut ViewContext<ResourceCenterMainView>) -> Vec<Section> {
    let mut sections = vec![Section::Changelog()];

    if FeatureFlag::AvatarInTabBar.is_enabled() {
        return sections;
    }

    let get_started = FeatureSectionData {
        section_name: FeatureSection::GettingStarted,
        items: vec![
            FeatureItem::new(
                tr!("resource_center.create_first_block"),
                tr!("resource_center.create_first_block_description"),
                Tip::Hint(TipHint::CreateBlock),
                ctx,
            ),
            FeatureItem::new(
                tr!("resource_center.navigate_blocks"),
                tr!("resource_center.navigate_blocks_description"),
                Tip::Hint(TipHint::BlockSelect),
                ctx,
            ),
            FeatureItem::new(
                tr!("resource_center.take_action_on_block"),
                tr!("resource_center.take_action_on_block_description"),
                Tip::Hint(TipHint::BlockAction),
                ctx,
            ),
            FeatureItem::new(
                tr!("resource_center.open_command_palette"),
                tr!("resource_center.open_command_palette_description"),
                Tip::Action(TipAction::CommandPalette),
                ctx,
            ),
            FeatureItem::new(
                tr!("resource_center.set_your_theme"),
                tr!("resource_center.set_your_theme_description"),
                Tip::Action(TipAction::ThemePicker),
                ctx,
            ),
        ],
    };
    sections.push(Section::Feature(get_started));

    let maximize_warp = FeatureSectionData {
        section_name: FeatureSection::MaximizeWarp,
        items: maximize_warp_items(ctx),
    };
    sections.push(Section::Feature(maximize_warp));

    let advanced_setup = ContentSectionData {
        section_name: FeatureSection::AdvancedSetup,
        items: vec![
            ContentItem {
                title: tr!("resource_center.use_custom_prompt"),
                description: tr!("resource_center.use_custom_prompt_description"),
                url: "https://docs.warp.dev/terminal/appearance/prompt",
                button_label: tr!("resource_center.view_documentation"),
            },
            ContentItem {
                title: tr!("resource_center.integrate_warp_with_ide"),
                description: tr!("resource_center.integrate_warp_with_ide_description"),
                url: "https://docs.warp.dev/terminal/integrations-and-plugins",
                button_label: tr!("resource_center.view_documentation"),
            },
            ContentItem {
                title: tr!("resource_center.how_warp_uses_warp"),
                description: tr!("resource_center.how_warp_uses_warp_description"),
                url: "https://www.warp.dev/blog/how-warp-uses-warp",
                button_label: tr!("resource_center.read_article"),
            },
        ],
    };
    sections.push(Section::Content(advanced_setup));

    sections
}

fn maximize_warp_items(ctx: &mut ViewContext<ResourceCenterMainView>) -> Vec<FeatureItem> {
    let mut maximize_warp_items = vec![];

    maximize_warp_items.push(FeatureItem::new(
        tr!("resource_center.command_search"),
        tr!("resource_center.command_search_description"),
        Tip::Action(TipAction::CommandSearch),
        ctx,
    ));

    maximize_warp_items.push(FeatureItem::new(
        tr!("resource_center.ai_command_search"),
        tr!("resource_center.ai_command_search_description"),
        Tip::Action(TipAction::AiCommandSearch),
        ctx,
    ));

    if ContextFlag::CreateNewSession.is_enabled() {
        maximize_warp_items.push(FeatureItem::new(
            tr!("resource_center.split_panes"),
            tr!("resource_center.split_panes_description"),
            Tip::Action(TipAction::SplitPane),
            ctx,
        ));
    }

    if ContextFlag::LaunchConfigurations.is_enabled() {
        maximize_warp_items.push(FeatureItem::new(
            tr!("resource_center.launch_configuration"),
            tr!("resource_center.launch_configuration_description"),
            Tip::Action(TipAction::SaveNewLaunchConfig),
            ctx,
        ));
    }

    maximize_warp_items
}
