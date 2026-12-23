// Copyright (C) Parity Technologies (UK) Ltd.
// SPDX-License-Identifier: Apache-2.0

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// 	http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! What each [`ProxyType`] may call, one function per proxy type.
//!
//! Unless a proxy type allows everything or nothing, it lists every pallet of this runtime: first
//! the allowed ones, then the denied ones, both in the order of the runtime definition. When
//! editing this file:
//!
//! - Never add a `_` arm. Without one, a new pallet does not compile until every proxy type says
//!   `true` or `false` for it, and neither does a new call of a pallet that is listed call by call.
//! - `RuntimeCall::Pallet(..) => true` also allows every call the pallet gets in the future. Use it
//!   only if the proxy type is meant for the whole pallet, otherwise list the calls.
//! - `NonTransfer` makes a promise about each call, so it always lists the calls.
//!
//! `__Ignore` is a variant that FRAME adds to every `Call`. It can't be constructed.

#![deny(clippy::wildcard_enum_match_arm)]

use crate::{ProxyType, RuntimeCall};
use frame_support::traits::InstanceFilter;

impl InstanceFilter<RuntimeCall> for ProxyType {
	fn filter(&self, c: &RuntimeCall) -> bool {
		match self {
			ProxyType::Any => true,
			ProxyType::Staking => staking(c),
			ProxyType::StakingOperator => staking_operator(c),
		}
	}

	fn is_superset(&self, o: &Self) -> bool {
		match (self, o) {
			(x, y) if x == y => true,
			(ProxyType::Any, _) => true,
			(_, ProxyType::Any) => false,
			(ProxyType::Staking, ProxyType::StakingOperator) => true,
			_ => false,
		}
	}
}

/// Filter of [`ProxyType::Staking`].
fn staking(c: &RuntimeCall) -> bool {
	match c {
		// Allowed: the calls marked `true`.
		RuntimeCall::Utility(call) => match call {
			pallet_utility::Call::batch { .. } => true,
			pallet_utility::Call::as_derivative { .. } => false,
			pallet_utility::Call::batch_all { .. } => true,
			pallet_utility::Call::dispatch_as { .. } => false,
			pallet_utility::Call::force_batch { .. } => true,
			pallet_utility::Call::with_weight { .. } => false,
			pallet_utility::Call::if_else { .. } => false,
			pallet_utility::Call::dispatch_as_fallible { .. } => false,
			pallet_utility::Call::__Ignore(..) => false,
		},
		RuntimeCall::Proxy(call) => match call {
			pallet_proxy::Call::proxy { .. } => false,
			// Only to manage `StakingOperator` proxies.
			pallet_proxy::Call::add_proxy { proxy_type, .. } =>
				matches!(proxy_type, ProxyType::StakingOperator),
			// Only to manage `StakingOperator` proxies.
			pallet_proxy::Call::remove_proxy { proxy_type, .. } =>
				matches!(proxy_type, ProxyType::StakingOperator),
			pallet_proxy::Call::remove_proxies { .. } => false,
			pallet_proxy::Call::create_pure { .. } => false,
			pallet_proxy::Call::kill_pure { .. } => false,
			pallet_proxy::Call::announce { .. } => false,
			pallet_proxy::Call::remove_announcement { .. } => false,
			pallet_proxy::Call::reject_announcement { .. } => false,
			pallet_proxy::Call::proxy_announced { .. } => false,
			pallet_proxy::Call::poke_deposit { .. } => false,
			pallet_proxy::Call::__Ignore(..) => false,
		},
		RuntimeCall::Session(call) => match call {
			pallet_session::Call::set_keys { .. } => true,
			pallet_session::Call::purge_keys { .. } => true,
			pallet_session::Call::__Ignore(..) => false,
		},

		// Denied: every call.
		RuntimeCall::System(..) => false,
		RuntimeCall::ParachainSystem(..) => false,
		RuntimeCall::Timestamp(..) => false,
		RuntimeCall::ParachainInfo(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::CollatorSelection(..) => false,
		RuntimeCall::ValidatorCollators(..) => false,
		RuntimeCall::XcmpQueue(..) => false,
		RuntimeCall::PolkadotXcm(..) => false,
		RuntimeCall::CumulusXcm(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::TransactionStorage(..) => false,
		RuntimeCall::HopPromotion(..) => false,
		RuntimeCall::DataRenewal(..) => false,
	}
}

/// Filter of [`ProxyType::StakingOperator`].
fn staking_operator(c: &RuntimeCall) -> bool {
	match c {
		// Allowed: the calls marked `true`.
		RuntimeCall::Utility(call) => match call {
			pallet_utility::Call::batch { .. } => true,
			pallet_utility::Call::as_derivative { .. } => false,
			pallet_utility::Call::batch_all { .. } => true,
			pallet_utility::Call::dispatch_as { .. } => false,
			pallet_utility::Call::force_batch { .. } => true,
			pallet_utility::Call::with_weight { .. } => false,
			pallet_utility::Call::if_else { .. } => false,
			pallet_utility::Call::dispatch_as_fallible { .. } => false,
			pallet_utility::Call::__Ignore(..) => false,
		},
		RuntimeCall::Session(call) => match call {
			pallet_session::Call::set_keys { .. } => true,
			pallet_session::Call::purge_keys { .. } => true,
			pallet_session::Call::__Ignore(..) => false,
		},

		// Denied: every call.
		RuntimeCall::System(..) => false,
		RuntimeCall::ParachainSystem(..) => false,
		RuntimeCall::Timestamp(..) => false,
		RuntimeCall::ParachainInfo(..) => false,
		RuntimeCall::Proxy(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::CollatorSelection(..) => false,
		RuntimeCall::ValidatorCollators(..) => false,
		RuntimeCall::XcmpQueue(..) => false,
		RuntimeCall::PolkadotXcm(..) => false,
		RuntimeCall::CumulusXcm(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::TransactionStorage(..) => false,
		RuntimeCall::HopPromotion(..) => false,
		RuntimeCall::DataRenewal(..) => false,
	}
}
