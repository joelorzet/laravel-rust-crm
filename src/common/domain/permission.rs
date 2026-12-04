use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Permission {
    ViewWorkspace,
    ManageCustomers,
    ManageProjects,
    ManageOrders,
    ManageProducts,
    ManageMembers,
}

impl Permission {
    pub const ALL: [Self; 6] = [
        Self::ViewWorkspace,
        Self::ManageCustomers,
        Self::ManageProjects,
        Self::ManageOrders,
        Self::ManageProducts,
        Self::ManageMembers,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::ViewWorkspace => "view_workspace",
            Self::ManageCustomers => "manage_customers",
            Self::ManageProjects => "manage_projects",
            Self::ManageOrders => "manage_orders",
            Self::ManageProducts => "manage_products",
            Self::ManageMembers => "manage_members",
        }
    }
}

impl fmt::Display for Permission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let action = match self {
            Self::ViewWorkspace => "view this workspace",
            Self::ManageCustomers => "manage customers",
            Self::ManageProjects => "manage projects",
            Self::ManageOrders => "manage orders",
            Self::ManageProducts => "manage products",
            Self::ManageMembers => "manage members",
        };

        f.write_str(action)
    }
}
