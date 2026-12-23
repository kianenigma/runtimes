// Copyright (C) Parity Technologies (UK) Ltd.
// This file is part of Cumulus.

// Cumulus is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// Cumulus is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with Cumulus.  If not, see <http://www.gnu.org/licenses/>.

//! What each [`ProxyType`] may call.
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
			ProxyType::NonTransfer => match c {
				// Allowed: the calls marked `true`.
				// The only pallet with a `_` arm: `System::do_task` exists only if a crate in the
				// same build enables `frame-system/experimental`, so it can't be named here.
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
				RuntimeCall::BridgeRelayers(call) => match call {
					pallet_bridge_relayers::Call::claim_rewards { .. } => true,
					pallet_bridge_relayers::Call::register { .. } => true,
					pallet_bridge_relayers::Call::deregister { .. } => true,
					pallet_bridge_relayers::Call::claim_rewards_to { .. } => false,
					pallet_bridge_relayers::Call::__Ignore(..) => false,
				},

				// Denied: every call.
				RuntimeCall::ParachainInfo(..) => false,
				RuntimeCall::Balances(..) => false,
				RuntimeCall::XcmpQueue(..) => false,
				RuntimeCall::PolkadotXcm(..) => false,
				RuntimeCall::CumulusXcm(..) => false,
				RuntimeCall::BridgeKusamaGrandpa(..) => false,
				RuntimeCall::BridgeKusamaParachains(..) => false,
				RuntimeCall::BridgeKusamaMessages(..) => false,
				RuntimeCall::XcmOverBridgeHubKusama(..) => false,
				RuntimeCall::EthereumInboundQueue(..) => false,
				RuntimeCall::EthereumOutboundQueue(..) => false,
				RuntimeCall::EthereumBeaconClient(..) => false,
				RuntimeCall::EthereumSystem(..) => false,
				RuntimeCall::EthereumSystemV2(..) => false,
				RuntimeCall::EthereumInboundQueueV2(..) => false,
				RuntimeCall::EthereumOutboundQueueV2(..) => false,
				RuntimeCall::MessageQueue(..) => false,
			},
			ProxyType::CancelProxy => match c {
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
				RuntimeCall::BridgeRelayers(..) => false,
				RuntimeCall::BridgeKusamaGrandpa(..) => false,
				RuntimeCall::BridgeKusamaParachains(..) => false,
				RuntimeCall::BridgeKusamaMessages(..) => false,
				RuntimeCall::XcmOverBridgeHubKusama(..) => false,
				RuntimeCall::EthereumInboundQueue(..) => false,
				RuntimeCall::EthereumOutboundQueue(..) => false,
				RuntimeCall::EthereumBeaconClient(..) => false,
				RuntimeCall::EthereumSystem(..) => false,
				RuntimeCall::EthereumSystemV2(..) => false,
				RuntimeCall::EthereumInboundQueueV2(..) => false,
				RuntimeCall::EthereumOutboundQueueV2(..) => false,
				RuntimeCall::MessageQueue(..) => false,
			},
			ProxyType::Collator => match c {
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
				RuntimeCall::Proxy(..) => false,
				RuntimeCall::BridgeRelayers(..) => false,
				RuntimeCall::BridgeKusamaGrandpa(..) => false,
				RuntimeCall::BridgeKusamaParachains(..) => false,
				RuntimeCall::BridgeKusamaMessages(..) => false,
				RuntimeCall::XcmOverBridgeHubKusama(..) => false,
				RuntimeCall::EthereumInboundQueue(..) => false,
				RuntimeCall::EthereumOutboundQueue(..) => false,
				RuntimeCall::EthereumBeaconClient(..) => false,
				RuntimeCall::EthereumSystem(..) => false,
				RuntimeCall::EthereumSystemV2(..) => false,
				RuntimeCall::EthereumInboundQueueV2(..) => false,
				RuntimeCall::EthereumOutboundQueueV2(..) => false,
				RuntimeCall::MessageQueue(..) => false,
			},
		}
	}

	fn is_superset(&self, o: &Self) -> bool {
		match (self, o) {
			(x, y) if x == y => true,
			(ProxyType::Any, _) => true,
			(_, ProxyType::Any) => false,
			(ProxyType::NonTransfer, ProxyType::Collator) => true,
			(ProxyType::NonTransfer, ProxyType::CancelProxy) => true,
			_ => false,
		}
	}
}
