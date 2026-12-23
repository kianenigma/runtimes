// Copyright (c) 2023 Encointer Association
// This file is part of Encointer
//
// Encointer is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// Encointer is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with Encointer.  If not, see <http://www.gnu.org/licenses/>.

//! What each [`ProxyType`] may call, one function per proxy type.
//!
//! Unless a proxy type allows everything or nothing, it lists every pallet of this runtime: first
//! the allowed ones, then the denied ones, both in the order of the runtime definition. When
//! editing this file:
//!
//! - A pallet with at least one allowed call lists all its calls, each `true` or `false`. Never
//!   write `RuntimeCall::Pallet(..) => true`: it would also allow the calls the pallet gets in the
//!   future.
//! - A pallet without allowed calls is `RuntimeCall::Pallet(..) => false`. This is the only
//!   shorthand.
//! - Never add a `_` arm.
//!
//! So a new pallet, or a new call of a pallet with allowed calls, does not compile until every
//! proxy type concerned says `true` or `false` for it. Clippy and the test at the end of this file
//! enforce these rules.
//!
//! `__Ignore` is a variant that FRAME adds to every `Call`. It can't be constructed.

#![deny(
	clippy::allow_attributes_without_reason,
	clippy::enum_glob_use,
	clippy::match_wildcard_for_single_variants,
	clippy::wildcard_enum_match_arm,
	unreachable_patterns
)]

use crate::{ProxyType, RuntimeCall};
use frame_support::traits::InstanceFilter;

impl InstanceFilter<RuntimeCall> for ProxyType {
	fn filter(&self, c: &RuntimeCall) -> bool {
		match self {
			ProxyType::Any => true,
			ProxyType::NonTransfer => non_transfer(c),
			ProxyType::BazaarEdit => bazaar_edit(c),
		}
	}

	fn is_superset(&self, o: &Self) -> bool {
		match (self, o) {
			(x, y) if x == y => true,
			(ProxyType::Any, _) => true,
			(_, ProxyType::Any) => false,
			(ProxyType::NonTransfer, ProxyType::BazaarEdit) => true,
			_ => false,
		}
	}
}

/// Filter of [`ProxyType::NonTransfer`].
fn non_transfer(c: &RuntimeCall) -> bool {
	match c {
		// Pallets with allowed calls: every call is listed.
		#[allow(
			clippy::wildcard_enum_match_arm,
			clippy::match_like_matches_macro,
			reason = "`do_task` exists only if a crate in the same build enables \
				`frame-system/experimental`, so it can't be named here"
		)]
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
		RuntimeCall::Collective(call) => match call {
			pallet_collective::Call::set_members { .. } => true,
			pallet_collective::Call::execute { .. } => true,
			pallet_collective::Call::propose { .. } => true,
			pallet_collective::Call::vote { .. } => true,
			pallet_collective::Call::disapprove_proposal { .. } => true,
			pallet_collective::Call::close { .. } => true,
			pallet_collective::Call::kill { .. } => true,
			pallet_collective::Call::release_proposal_cost { .. } => true,
			pallet_collective::Call::__Ignore(..) => false,
		},
		RuntimeCall::Membership(call) => match call {
			pallet_membership::Call::add_member { .. } => true,
			pallet_membership::Call::remove_member { .. } => true,
			pallet_membership::Call::swap_member { .. } => true,
			pallet_membership::Call::reset_members { .. } => true,
			pallet_membership::Call::change_key { .. } => true,
			pallet_membership::Call::set_prime { .. } => true,
			pallet_membership::Call::clear_prime { .. } => true,
			pallet_membership::Call::__Ignore(..) => false,
		},
		RuntimeCall::EncointerScheduler(call) => match call {
			pallet_encointer_scheduler::Call::next_phase { .. } => true,
			pallet_encointer_scheduler::Call::push_by_one_day { .. } => true,
			pallet_encointer_scheduler::Call::set_phase_duration { .. } => true,
			pallet_encointer_scheduler::Call::set_next_phase_timestamp { .. } => true,
			pallet_encointer_scheduler::Call::__Ignore(..) => false,
		},
		RuntimeCall::EncointerCeremonies(call) => match call {
			pallet_encointer_ceremonies::Call::register_participant { .. } => true,
			pallet_encointer_ceremonies::Call::upgrade_registration { .. } => true,
			pallet_encointer_ceremonies::Call::unregister_participant { .. } => true,
			pallet_encointer_ceremonies::Call::attest_attendees { .. } => true,
			pallet_encointer_ceremonies::Call::endorse_newcomer { .. } => true,
			pallet_encointer_ceremonies::Call::claim_rewards { .. } => true,
			pallet_encointer_ceremonies::Call::set_inactivity_timeout { .. } => true,
			pallet_encointer_ceremonies::Call::set_endorsement_tickets_per_bootstrapper {
				..
			} => true,
			pallet_encointer_ceremonies::Call::set_endorsement_tickets_per_reputable { .. } => true,
			pallet_encointer_ceremonies::Call::set_reputation_lifetime { .. } => true,
			pallet_encointer_ceremonies::Call::set_meetup_time_offset { .. } => true,
			pallet_encointer_ceremonies::Call::set_time_tolerance { .. } => true,
			pallet_encointer_ceremonies::Call::set_location_tolerance { .. } => true,
			pallet_encointer_ceremonies::Call::purge_community_ceremony { .. } => true,
			pallet_encointer_ceremonies::Call::__Ignore(..) => false,
		},
		RuntimeCall::EncointerCommunities(call) => match call {
			pallet_encointer_communities::Call::new_community { .. } => true,
			pallet_encointer_communities::Call::add_location { .. } => true,
			pallet_encointer_communities::Call::remove_location { .. } => true,
			pallet_encointer_communities::Call::update_community_metadata { .. } => true,
			pallet_encointer_communities::Call::update_demurrage { .. } => true,
			pallet_encointer_communities::Call::update_nominal_income { .. } => true,
			pallet_encointer_communities::Call::set_min_solar_trip_time_s { .. } => true,
			pallet_encointer_communities::Call::set_max_speed_mps { .. } => true,
			pallet_encointer_communities::Call::purge_community { .. } => true,
			pallet_encointer_communities::Call::__Ignore(..) => false,
		},
		RuntimeCall::EncointerBazaar(call) => match call {
			pallet_encointer_bazaar::Call::create_business { .. } => true,
			pallet_encointer_bazaar::Call::update_business { .. } => true,
			pallet_encointer_bazaar::Call::delete_business { .. } => true,
			pallet_encointer_bazaar::Call::create_offering { .. } => true,
			pallet_encointer_bazaar::Call::update_offering { .. } => true,
			pallet_encointer_bazaar::Call::delete_offering { .. } => true,
			pallet_encointer_bazaar::Call::__Ignore(..) => false,
		},
		RuntimeCall::EncointerReputationCommitments(call) => match call {
			pallet_encointer_reputation_commitments::Call::register_purpose { .. } => true,
			pallet_encointer_reputation_commitments::Call::commit_reputation { .. } => true,
			pallet_encointer_reputation_commitments::Call::__Ignore(..) => false,
		},
		RuntimeCall::EncointerDemocracy(call) => match call {
			pallet_encointer_democracy::Call::submit_proposal { .. } => true,
			pallet_encointer_democracy::Call::vote { .. } => true,
			pallet_encointer_democracy::Call::update_proposal_state { .. } => true,
			pallet_encointer_democracy::Call::__Ignore(..) => false,
		},
		RuntimeCall::EncointerReputationRings(call) => match call {
			pallet_encointer_reputation_rings::Call::register_bandersnatch_key { .. } => true,
			pallet_encointer_reputation_rings::Call::initiate_rings { .. } => true,
			pallet_encointer_reputation_rings::Call::continue_ring_computation { .. } => true,
			pallet_encointer_reputation_rings::Call::__Ignore(..) => false,
		},

		// Pallets without allowed calls. Calls they get in the future are denied as well.
		RuntimeCall::ParachainInfo(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::XcmpQueue(..) => false,
		RuntimeCall::PolkadotXcm(..) => false,
		RuntimeCall::CumulusXcm(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::Scheduler(..) => false,
		RuntimeCall::EncointerBalances(..) => false,
		RuntimeCall::EncointerFaucet(..) => false,
		RuntimeCall::EncointerTreasuries(..) => false,
		RuntimeCall::EncointerOfflinePayment(..) => false,
	}
}

/// Filter of [`ProxyType::BazaarEdit`].
fn bazaar_edit(c: &RuntimeCall) -> bool {
	match c {
		// Pallets with allowed calls: every call is listed.
		RuntimeCall::EncointerBazaar(call) => match call {
			pallet_encointer_bazaar::Call::create_business { .. } => false,
			pallet_encointer_bazaar::Call::update_business { .. } => false,
			pallet_encointer_bazaar::Call::delete_business { .. } => false,
			pallet_encointer_bazaar::Call::create_offering { .. } => true,
			pallet_encointer_bazaar::Call::update_offering { .. } => true,
			pallet_encointer_bazaar::Call::delete_offering { .. } => true,
			pallet_encointer_bazaar::Call::__Ignore(..) => false,
		},

		// Pallets without allowed calls. Calls they get in the future are denied as well.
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
		RuntimeCall::Utility(..) => false,
		RuntimeCall::Proxy(..) => false,
		RuntimeCall::Scheduler(..) => false,
		RuntimeCall::Collective(..) => false,
		RuntimeCall::Membership(..) => false,
		RuntimeCall::EncointerScheduler(..) => false,
		RuntimeCall::EncointerCeremonies(..) => false,
		RuntimeCall::EncointerCommunities(..) => false,
		RuntimeCall::EncointerBalances(..) => false,
		RuntimeCall::EncointerReputationCommitments(..) => false,
		RuntimeCall::EncointerFaucet(..) => false,
		RuntimeCall::EncointerDemocracy(..) => false,
		RuntimeCall::EncointerTreasuries(..) => false,
		RuntimeCall::EncointerOfflinePayment(..) => false,
		RuntimeCall::EncointerReputationRings(..) => false,
	}
}

#[cfg(test)]
mod tests {
	/// Clippy can't reject `RuntimeCall::Pallet(..) => true`, so this test does.
	#[test]
	fn pallets_are_denied_or_list_their_calls() {
		for (i, line) in include_str!("proxy.rs").lines().enumerate() {
			let line = line.trim();
			if line.starts_with("RuntimeCall::") {
				assert!(
					line.ends_with("(call) => match call {") || line.ends_with("(..) => false,"),
					"proxy.rs:{}: list the calls of this pallet, or deny all of them: {line}",
					i + 1,
				);
			}
			assert!(!line.starts_with("_ => true"), "proxy.rs:{}: catch-all that allows", i + 1);
		}
	}
}
