
extern crate alloc;

use alloc::vec::Vec;

/// Import items from the SDK. The prelude contains common traits and macros.
use stylus_sdk::{alloy_primitives::U256, prelude::*};
// Define some persistent storage using the Solidity ABI.
// `Counter` will be the entrypoint.
sol_storage! {
    #[entrypoint]
    pub struct Counter {
        uint256 number;
    }
}

/// Declare that `Counter` is a contract with the following external methods.
/// Contract will be deployed on the arbitrum one mainnet
#[public]
impl Counter {
    /// Gets the number from storage.
    pub fn number(&self) -> U256 {
        self.number.get()
    }

    /// Sets a number in storage to a user-specified value.
    pub fn mul_number_smartcache_mainnet(&mut self, new_number: U256) {
        self.number.set(new_number * self.number.get());
    }

     /// Sets a number in storage to a user-specified value.
    pub fn set_number_smartcache_arbitrum_mainnet_network(&mut self, new_number: U256) {
        self.number.set(new_number);
    }

    /// Sets a number in storage to a user-specified value.
    pub fn add_number_smartcache_arb_mainnet(&mut self, new_number: U256) {
        self.number.set(new_number + self.number.get());
    }

    /// increment_mainnet_arb `number` and updates its value in storage.
    pub fn increment_mainnet_arb(&mut self) {
        let number = self.number.get();
        self.set_number_smartcache_arbitrum_mainnet_network(number + U256::from(1));
    }
}