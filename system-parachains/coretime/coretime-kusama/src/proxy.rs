// Copyright (C) Parity Technologies and the various Polkadot contributors, see Contributions.md
// for a list of specific contributors.
// SPDX-License-Identifier: Apache-2.0

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// http://www.apache.org/licenses/LICENSE-2.0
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
			ProxyType::NonTransfer => non_transfer(c),
			ProxyType::CancelProxy => cancel_proxy(c),
			ProxyType::Broker => broker(c),
			ProxyType::CoretimeRenewer => coretime_renewer(c),
			ProxyType::OnDemandPurchaser => on_demand_purchaser(c),
			ProxyType::Collator => collator(c),
			// TODO(ahm-v2): the registrar calls, once the control plane is on this chain.
			// `NonTransfer` is a superset of this type, so it has to allow them as well.
			#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
			ProxyType::ParaRegistration => false,
		}
	}

	fn is_superset(&self, o: &Self) -> bool {
		match (self, o) {
			(x, y) if x == y => true,
			(ProxyType::Any, _) => true,
			(_, ProxyType::Any) => false,
			(ProxyType::Broker, ProxyType::CoretimeRenewer) => true,
			(ProxyType::Broker, ProxyType::OnDemandPurchaser) => true,
			(ProxyType::NonTransfer, ProxyType::Collator) => true,
			#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
			(ProxyType::NonTransfer, ProxyType::ParaRegistration) => true,
			_ => false,
		}
	}
}

/// Filter of [`ProxyType::NonTransfer`].
fn non_transfer(c: &RuntimeCall) -> bool {
	match c {
		// Allowed: the calls marked `true`.
		// The only pallet with a `_` arm: `System::do_task` exists only if a crate in the same
		// build enables `frame-system/experimental`, so it can't be named here.
		#[allow(clippy::wildcard_enum_match_arm, clippy::match_like_matches_macro)]
		RuntimeCall::System(call) => match call {
			frame_system::Call::remark { .. } => true,
			frame_system::Call::set_heap_pages { .. } => true,
			frame_system::Call::set_code { .. } => true,
			frame_system::Call::set_code_without_checks { .. } => true,
			frame_system::Call::set_storage { .. } => true,
			frame_system::Call::kill_storage { .. } => true,
			frame_system::Call::kill_prefix { .. } => true,
			frame_system::Call::remark_with_event { .. } => true,
			frame_system::Call::authorize_upgrade { .. } => true,
			frame_system::Call::authorize_upgrade_without_checks { .. } => true,
			frame_system::Call::apply_authorized_upgrade { .. } => true,
			_ => false,
		},
		RuntimeCall::ParachainSystem(call) => match call {
			cumulus_pallet_parachain_system::Call::set_validation_data { .. } => true,
			cumulus_pallet_parachain_system::Call::sudo_send_upward_message { .. } => true,
			cumulus_pallet_parachain_system::Call::__Ignore(..) => false,
		},
		RuntimeCall::Timestamp(call) => match call {
			pallet_timestamp::Call::set { .. } => true,
			pallet_timestamp::Call::__Ignore(..) => false,
		},
		RuntimeCall::CollatorSelection(call) => match call {
			pallet_collator_selection::Call::set_invulnerables { .. } => true,
			pallet_collator_selection::Call::set_desired_candidates { .. } => true,
			pallet_collator_selection::Call::set_candidacy_bond { .. } => true,
			pallet_collator_selection::Call::register_as_candidate { .. } => true,
			pallet_collator_selection::Call::leave_intent { .. } => true,
			pallet_collator_selection::Call::add_invulnerable { .. } => true,
			pallet_collator_selection::Call::remove_invulnerable { .. } => true,
			pallet_collator_selection::Call::update_bond { .. } => true,
			pallet_collator_selection::Call::take_candidate_slot { .. } => true,
			pallet_collator_selection::Call::__Ignore(..) => false,
		},
		RuntimeCall::Session(call) => match call {
			pallet_session::Call::set_keys { .. } => true,
			pallet_session::Call::purge_keys { .. } => true,
			pallet_session::Call::__Ignore(..) => false,
		},
		RuntimeCall::Utility(call) => match call {
			pallet_utility::Call::batch { .. } => true,
			pallet_utility::Call::as_derivative { .. } => true,
			pallet_utility::Call::batch_all { .. } => true,
			pallet_utility::Call::dispatch_as { .. } => true,
			pallet_utility::Call::force_batch { .. } => true,
			pallet_utility::Call::with_weight { .. } => true,
			pallet_utility::Call::if_else { .. } => true,
			pallet_utility::Call::dispatch_as_fallible { .. } => true,
			pallet_utility::Call::__Ignore(..) => false,
		},
		RuntimeCall::Multisig(call) => match call {
			pallet_multisig::Call::as_multi_threshold_1 { .. } => true,
			pallet_multisig::Call::as_multi { .. } => true,
			pallet_multisig::Call::approve_as_multi { .. } => true,
			pallet_multisig::Call::cancel_as_multi { .. } => true,
			pallet_multisig::Call::poke_deposit { .. } => true,
			pallet_multisig::Call::__Ignore(..) => false,
		},
		RuntimeCall::Proxy(call) => match call {
			pallet_proxy::Call::proxy { .. } => true,
			pallet_proxy::Call::add_proxy { .. } => true,
			pallet_proxy::Call::remove_proxy { .. } => true,
			pallet_proxy::Call::remove_proxies { .. } => true,
			pallet_proxy::Call::create_pure { .. } => true,
			pallet_proxy::Call::kill_pure { .. } => true,
			pallet_proxy::Call::announce { .. } => true,
			pallet_proxy::Call::remove_announcement { .. } => true,
			pallet_proxy::Call::reject_announcement { .. } => true,
			pallet_proxy::Call::proxy_announced { .. } => true,
			pallet_proxy::Call::poke_deposit { .. } => true,
			pallet_proxy::Call::__Ignore(..) => false,
		},
		RuntimeCall::Broker(call) => match call {
			pallet_broker::Call::configure { .. } => false,
			pallet_broker::Call::reserve { .. } => false,
			pallet_broker::Call::unreserve { .. } => false,
			pallet_broker::Call::set_lease { .. } => false,
			pallet_broker::Call::start_sales { .. } => false,
			pallet_broker::Call::purchase { .. } => false,
			pallet_broker::Call::renew { .. } => false,
			pallet_broker::Call::transfer { .. } => false,
			pallet_broker::Call::partition { .. } => false,
			pallet_broker::Call::interlace { .. } => false,
			// Essentially a transfer of a region NFT.
			pallet_broker::Call::assign { .. } => false,
			// Doesn't transfer, but it defines the account to be paid for contributions.
			pallet_broker::Call::pool { .. } => false,
			pallet_broker::Call::claim_revenue { .. } => true,
			pallet_broker::Call::purchase_credit { .. } => false,
			pallet_broker::Call::drop_region { .. } => true,
			pallet_broker::Call::drop_contribution { .. } => true,
			pallet_broker::Call::drop_history { .. } => true,
			pallet_broker::Call::drop_renewal { .. } => true,
			pallet_broker::Call::request_core_count { .. } => false,
			pallet_broker::Call::notify_core_count { .. } => false,
			pallet_broker::Call::notify_revenue { .. } => false,
			pallet_broker::Call::enable_auto_renew { .. } => false,
			pallet_broker::Call::disable_auto_renew { .. } => false,
			pallet_broker::Call::force_reserve { .. } => false,
			pallet_broker::Call::remove_lease { .. } => false,
			pallet_broker::Call::remove_assignment { .. } => false,
			pallet_broker::Call::remove_potential_renewal { .. } => false,
			pallet_broker::Call::force_transfer { .. } => false,
			pallet_broker::Call::swap_leases { .. } => false,
			pallet_broker::Call::__Ignore(..) => false,
		},

		// Denied: every call.
		RuntimeCall::ParachainInfo(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::XcmpQueue(..) => false,
		RuntimeCall::PolkadotXcm(..) => false,
		RuntimeCall::CumulusXcm(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
		RuntimeCall::CtMigrator(..) => false,
	}
}

/// Filter of [`ProxyType::CancelProxy`].
fn cancel_proxy(c: &RuntimeCall) -> bool {
	match c {
		// Allowed: every call.
		RuntimeCall::Utility(..) => true,
		RuntimeCall::Multisig(..) => true,

		// Allowed: the calls marked `true`.
		RuntimeCall::Proxy(call) => match call {
			pallet_proxy::Call::proxy { .. } => false,
			pallet_proxy::Call::add_proxy { .. } => false,
			pallet_proxy::Call::remove_proxy { .. } => false,
			pallet_proxy::Call::remove_proxies { .. } => false,
			pallet_proxy::Call::create_pure { .. } => false,
			pallet_proxy::Call::kill_pure { .. } => false,
			pallet_proxy::Call::announce { .. } => false,
			pallet_proxy::Call::remove_announcement { .. } => false,
			pallet_proxy::Call::reject_announcement { .. } => true,
			pallet_proxy::Call::proxy_announced { .. } => false,
			pallet_proxy::Call::poke_deposit { .. } => false,
			pallet_proxy::Call::__Ignore(..) => false,
		},

		// Denied: every call.
		RuntimeCall::System(..) => false,
		RuntimeCall::ParachainSystem(..) => false,
		RuntimeCall::Timestamp(..) => false,
		RuntimeCall::ParachainInfo(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::CollatorSelection(..) => false,
		RuntimeCall::Session(..) => false,
		RuntimeCall::XcmpQueue(..) => false,
		RuntimeCall::PolkadotXcm(..) => false,
		RuntimeCall::CumulusXcm(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::Broker(..) => false,
		#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
		RuntimeCall::CtMigrator(..) => false,
	}
}

/// Filter of [`ProxyType::Broker`].
fn broker(c: &RuntimeCall) -> bool {
	match c {
		// Allowed: every call.
		RuntimeCall::Utility(..) => true,
		RuntimeCall::Multisig(..) => true,
		RuntimeCall::Broker(..) => true,

		// Denied: every call.
		RuntimeCall::System(..) => false,
		RuntimeCall::ParachainSystem(..) => false,
		RuntimeCall::Timestamp(..) => false,
		RuntimeCall::ParachainInfo(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::CollatorSelection(..) => false,
		RuntimeCall::Session(..) => false,
		RuntimeCall::XcmpQueue(..) => false,
		RuntimeCall::PolkadotXcm(..) => false,
		RuntimeCall::CumulusXcm(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::Proxy(..) => false,
		#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
		RuntimeCall::CtMigrator(..) => false,
	}
}

/// Filter of [`ProxyType::CoretimeRenewer`].
fn coretime_renewer(c: &RuntimeCall) -> bool {
	match c {
		// Allowed: every call.
		RuntimeCall::Utility(..) => true,
		RuntimeCall::Multisig(..) => true,

		// Allowed: the calls marked `true`.
		RuntimeCall::Broker(call) => match call {
			pallet_broker::Call::configure { .. } => false,
			pallet_broker::Call::reserve { .. } => false,
			pallet_broker::Call::unreserve { .. } => false,
			pallet_broker::Call::set_lease { .. } => false,
			pallet_broker::Call::start_sales { .. } => false,
			pallet_broker::Call::purchase { .. } => false,
			pallet_broker::Call::renew { .. } => true,
			pallet_broker::Call::transfer { .. } => false,
			pallet_broker::Call::partition { .. } => false,
			pallet_broker::Call::interlace { .. } => false,
			pallet_broker::Call::assign { .. } => false,
			pallet_broker::Call::pool { .. } => false,
			pallet_broker::Call::claim_revenue { .. } => false,
			pallet_broker::Call::purchase_credit { .. } => false,
			pallet_broker::Call::drop_region { .. } => false,
			pallet_broker::Call::drop_contribution { .. } => false,
			pallet_broker::Call::drop_history { .. } => false,
			pallet_broker::Call::drop_renewal { .. } => false,
			pallet_broker::Call::request_core_count { .. } => false,
			pallet_broker::Call::notify_core_count { .. } => false,
			pallet_broker::Call::notify_revenue { .. } => false,
			pallet_broker::Call::enable_auto_renew { .. } => false,
			pallet_broker::Call::disable_auto_renew { .. } => false,
			pallet_broker::Call::force_reserve { .. } => false,
			pallet_broker::Call::remove_lease { .. } => false,
			pallet_broker::Call::remove_assignment { .. } => false,
			pallet_broker::Call::remove_potential_renewal { .. } => false,
			pallet_broker::Call::force_transfer { .. } => false,
			pallet_broker::Call::swap_leases { .. } => false,
			pallet_broker::Call::__Ignore(..) => false,
		},

		// Denied: every call.
		RuntimeCall::System(..) => false,
		RuntimeCall::ParachainSystem(..) => false,
		RuntimeCall::Timestamp(..) => false,
		RuntimeCall::ParachainInfo(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::CollatorSelection(..) => false,
		RuntimeCall::Session(..) => false,
		RuntimeCall::XcmpQueue(..) => false,
		RuntimeCall::PolkadotXcm(..) => false,
		RuntimeCall::CumulusXcm(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::Proxy(..) => false,
		#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
		RuntimeCall::CtMigrator(..) => false,
	}
}

/// Filter of [`ProxyType::OnDemandPurchaser`].
fn on_demand_purchaser(c: &RuntimeCall) -> bool {
	match c {
		// Allowed: every call.
		RuntimeCall::Utility(..) => true,
		RuntimeCall::Multisig(..) => true,

		// Allowed: the calls marked `true`.
		RuntimeCall::Broker(call) => match call {
			pallet_broker::Call::configure { .. } => false,
			pallet_broker::Call::reserve { .. } => false,
			pallet_broker::Call::unreserve { .. } => false,
			pallet_broker::Call::set_lease { .. } => false,
			pallet_broker::Call::start_sales { .. } => false,
			pallet_broker::Call::purchase { .. } => false,
			pallet_broker::Call::renew { .. } => false,
			pallet_broker::Call::transfer { .. } => false,
			pallet_broker::Call::partition { .. } => false,
			pallet_broker::Call::interlace { .. } => false,
			pallet_broker::Call::assign { .. } => false,
			pallet_broker::Call::pool { .. } => false,
			pallet_broker::Call::claim_revenue { .. } => false,
			pallet_broker::Call::purchase_credit { .. } => true,
			pallet_broker::Call::drop_region { .. } => false,
			pallet_broker::Call::drop_contribution { .. } => false,
			pallet_broker::Call::drop_history { .. } => false,
			pallet_broker::Call::drop_renewal { .. } => false,
			pallet_broker::Call::request_core_count { .. } => false,
			pallet_broker::Call::notify_core_count { .. } => false,
			pallet_broker::Call::notify_revenue { .. } => false,
			pallet_broker::Call::enable_auto_renew { .. } => false,
			pallet_broker::Call::disable_auto_renew { .. } => false,
			pallet_broker::Call::force_reserve { .. } => false,
			pallet_broker::Call::remove_lease { .. } => false,
			pallet_broker::Call::remove_assignment { .. } => false,
			pallet_broker::Call::remove_potential_renewal { .. } => false,
			pallet_broker::Call::force_transfer { .. } => false,
			pallet_broker::Call::swap_leases { .. } => false,
			pallet_broker::Call::__Ignore(..) => false,
		},

		// Denied: every call.
		RuntimeCall::System(..) => false,
		RuntimeCall::ParachainSystem(..) => false,
		RuntimeCall::Timestamp(..) => false,
		RuntimeCall::ParachainInfo(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::CollatorSelection(..) => false,
		RuntimeCall::Session(..) => false,
		RuntimeCall::XcmpQueue(..) => false,
		RuntimeCall::PolkadotXcm(..) => false,
		RuntimeCall::CumulusXcm(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::Proxy(..) => false,
		#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
		RuntimeCall::CtMigrator(..) => false,
	}
}

/// Filter of [`ProxyType::Collator`].
fn collator(c: &RuntimeCall) -> bool {
	match c {
		// Allowed: every call.
		RuntimeCall::CollatorSelection(..) => true,
		RuntimeCall::Utility(..) => true,
		RuntimeCall::Multisig(..) => true,

		// Denied: every call.
		RuntimeCall::System(..) => false,
		RuntimeCall::ParachainSystem(..) => false,
		RuntimeCall::Timestamp(..) => false,
		RuntimeCall::ParachainInfo(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::Session(..) => false,
		RuntimeCall::XcmpQueue(..) => false,
		RuntimeCall::PolkadotXcm(..) => false,
		RuntimeCall::CumulusXcm(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::Proxy(..) => false,
		RuntimeCall::Broker(..) => false,
		#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
		RuntimeCall::CtMigrator(..) => false,
	}
}
