//! Lint rule implementations.
//!
//! Each rule lives in its own file and implements the [`Rule`] trait.

mod await_interactions;
mod context_in_play_function;
mod csf_component;
mod default_exports;
mod hierarchy_separator;
mod meta_inline_properties;
mod meta_satisfies_type;
mod no_redundant_story_name;
mod no_stories_of;
mod no_title_property_in_meta;
mod prefer_pascal_case;
mod story_exports;
mod use_storybook_expect;
mod use_storybook_testing_library;

use crate::rule::Rule;

/// Return the full set of available rules.
pub fn all_rules() -> Vec<Box<dyn Rule>> {
    vec![
        // CSF structure rules
        Box::new(default_exports::DefaultExports),
        Box::new(story_exports::StoryExports),
        Box::new(csf_component::CsfComponent),
        // CSF strict rules
        Box::new(no_stories_of::NoStoriesOf),
        Box::new(no_title_property_in_meta::NoTitlePropertyInMeta),
        // Recommended rules
        Box::new(hierarchy_separator::HierarchySeparator),
        Box::new(no_redundant_story_name::NoRedundantStoryName),
        Box::new(prefer_pascal_case::PreferPascalCase),
        Box::new(meta_inline_properties::MetaInlineProperties),
        Box::new(meta_satisfies_type::MetaSatisfiesType),
        // Addon interactions rules
        Box::new(use_storybook_testing_library::UseStorybookTestingLibrary),
        Box::new(use_storybook_expect::UseStorybookExpect),
        Box::new(await_interactions::AwaitInteractions),
        Box::new(context_in_play_function::ContextInPlayFunction),
    ]
}
