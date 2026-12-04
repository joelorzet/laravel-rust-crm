/// A person who can sign in. What they may do depends on the organization they act in.
#[derive(Clone, Debug, PartialEq)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
}
