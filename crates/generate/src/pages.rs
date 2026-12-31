//! Every page on the site, in the order the site map lists them.
use facts::{MODELS, ModelKind, SHORTLISTS};
use rules::apps::TASKS;
use site::{
    agent_guide, agents, app, benchmarks, best, builders, coding, compare, cost, directory, find, frame::Page,
    hardware, hardware_detail, home, info, local_cost, local_list, local_model, local_page, make, map, model, plans,
    setup, sources, tools_page,
};

/// The models with a page of their own.
fn general() -> impl Iterator<Item = &'static facts::Model> {
    MODELS.iter().filter(|m| m.kind == ModelKind::General)
}

pub fn all() -> Vec<Page> {
    let mut pages = vec![home::page(), find::page(None)];
    pages.extend(TASKS.iter().map(|t| find::page(Some(t))));
    pages.push(plans::page());
    pages.extend(app::all());
    pages.push(agents::page());
    pages.extend(agent_guide::all());
    pages.extend([map::page(), directory::page(), model::specialists()]);
    pages.extend(general().map(model::page));
    pages.extend([
        compare::page(),
        cost::page(),
        coding::page(),
        tools_page::page(),
        builders::page(),
        make::page(),
        best::index(),
    ]);
    pages.extend(SHORTLISTS.iter().map(best::page));
    pages.extend([info::changelog(), info::methods(), benchmarks::page(), sources::page()]);
    pages.extend([local_page::page(), local_list::page()]);
    pages.extend(local_model::all());
    pages.push(hardware::page());
    pages.extend(hardware_detail::all());
    pages.extend([setup::page(), local_cost::page(), info::not_found()]);
    pages
}

/// Styles written for one page alone: Home's answers, and each model's effort settings.
pub fn own_css(p: &Page) -> String {
    if p.path == "/" {
        return home::answer_styles();
    }
    general()
        .find(|m| model::path(m) == p.path)
        .map_or_else(String::new, model::effort_styles)
}

/// Where a page's file goes in dist/: "/" is index.html, "/apps/claude" is apps/claude.html.
pub fn file(p: &Page) -> String {
    match &p.path[1..] {
        "" => "index.html".into(),
        path => format!("{path}.html"),
    }
}
