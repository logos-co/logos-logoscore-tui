pub mod call;
pub mod dashboard;
pub mod events;
pub mod help;
pub mod modules;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Dashboard,
    Modules,
    Call,
    Events,
}

impl View {
    pub const ALL: [View; 4] = [View::Dashboard, View::Modules, View::Call, View::Events];

    pub fn label(&self) -> &'static str {
        match self {
            View::Dashboard => "Dashboard",
            View::Modules => "Modules",
            View::Call => "Call",
            View::Events => "Events",
        }
    }

    pub fn index(&self) -> usize {
        match self {
            View::Dashboard => 0,
            View::Modules => 1,
            View::Call => 2,
            View::Events => 3,
        }
    }

    pub fn from_index(i: usize) -> Option<View> {
        View::ALL.get(i).copied()
    }

    pub fn next(&self) -> View {
        let i = (self.index() + 1) % View::ALL.len();
        View::ALL[i]
    }

    pub fn prev(&self) -> View {
        let i = if self.index() == 0 {
            View::ALL.len() - 1
        } else {
            self.index() - 1
        };
        View::ALL[i]
    }
}
