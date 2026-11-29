use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Error {
    NotInitiated = 1,
    AlreadyInitiated = 2,
    NotFound = 3
}