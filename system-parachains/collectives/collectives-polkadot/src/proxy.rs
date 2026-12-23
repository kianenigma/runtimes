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

use crate::{fellowship, ProxyType, Runtime, RuntimeCall};
use frame_support::traits::InstanceFilter;
use pallet_referenda::{ReferendumInfo, ReferendumInfoFor, TracksInfo as _};

/// The track of an ongoing Fellowship referendum.
///
/// Reads the referendum from storage. Proxy filters aren't metered, but it's one read and only
/// `ProxyType::Track` proxies do it.
fn fellowship_track_of(index: u32) -> Option<fellowship::tracks::TrackId> {
	match ReferendumInfoFor::<Runtime, fellowship::FellowshipReferendaInstance>::get(index) {
		Some(ReferendumInfo::Ongoing(status)) => Some(status.track),
		_ => None,
	}
}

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
				RuntimeCall::Preimage(call) => match call {
					pallet_preimage::Call::note_preimage { .. } => true,
					pallet_preimage::Call::unnote_preimage { .. } => true,
					pallet_preimage::Call::request_preimage { .. } => true,
					pallet_preimage::Call::unrequest_preimage { .. } => true,
					pallet_preimage::Call::ensure_updated { .. } => true,
					pallet_preimage::Call::__Ignore(..) => false,
				},
				RuntimeCall::Alliance(call) => match call {
					pallet_alliance::Call::propose { .. } => true,
					pallet_alliance::Call::vote { .. } => true,
					pallet_alliance::Call::init_members { .. } => true,
					pallet_alliance::Call::disband { .. } => true,
					pallet_alliance::Call::set_rule { .. } => true,
					pallet_alliance::Call::announce { .. } => true,
					pallet_alliance::Call::remove_announcement { .. } => true,
					pallet_alliance::Call::join_alliance { .. } => true,
					pallet_alliance::Call::nominate_ally { .. } => true,
					pallet_alliance::Call::elevate_ally { .. } => true,
					pallet_alliance::Call::give_retirement_notice { .. } => true,
					pallet_alliance::Call::retire { .. } => true,
					pallet_alliance::Call::kick_member { .. } => true,
					pallet_alliance::Call::add_unscrupulous_items { .. } => true,
					pallet_alliance::Call::remove_unscrupulous_items { .. } => true,
					pallet_alliance::Call::close { .. } => true,
					pallet_alliance::Call::abdicate_fellow_status { .. } => true,
					pallet_alliance::Call::__Ignore(..) => false,
				},
				RuntimeCall::AllianceMotion(call) => match call {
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
				RuntimeCall::FellowshipCollective(call) => match call {
					pallet_ranked_collective::Call::add_member { .. } => true,
					pallet_ranked_collective::Call::promote_member { .. } => true,
					pallet_ranked_collective::Call::demote_member { .. } => true,
					pallet_ranked_collective::Call::remove_member { .. } => true,
					pallet_ranked_collective::Call::vote { .. } => true,
					pallet_ranked_collective::Call::cleanup_poll { .. } => true,
					pallet_ranked_collective::Call::exchange_member { .. } => true,
					pallet_ranked_collective::Call::__Ignore(..) => false,
				},
				RuntimeCall::FellowshipReferenda(call) => match call {
					pallet_referenda::Call::submit { .. } => true,
					pallet_referenda::Call::place_decision_deposit { .. } => true,
					pallet_referenda::Call::refund_decision_deposit { .. } => true,
					pallet_referenda::Call::cancel { .. } => true,
					pallet_referenda::Call::kill { .. } => true,
					pallet_referenda::Call::nudge_referendum { .. } => true,
					pallet_referenda::Call::one_fewer_deciding { .. } => true,
					pallet_referenda::Call::refund_submission_deposit { .. } => true,
					pallet_referenda::Call::slash_submission_deposit { .. } => true,
					pallet_referenda::Call::set_metadata { .. } => true,
					pallet_referenda::Call::__Ignore(..) => false,
				},
				RuntimeCall::FellowshipCore(call) => match call {
					pallet_core_fellowship::Call::bump { .. } => true,
					pallet_core_fellowship::Call::set_params { .. } => true,
					pallet_core_fellowship::Call::set_active { .. } => true,
					pallet_core_fellowship::Call::approve { .. } => true,
					pallet_core_fellowship::Call::induct { .. } => true,
					pallet_core_fellowship::Call::promote { .. } => true,
					pallet_core_fellowship::Call::promote_fast { .. } => true,
					pallet_core_fellowship::Call::offboard { .. } => true,
					pallet_core_fellowship::Call::submit_evidence { .. } => true,
					pallet_core_fellowship::Call::import { .. } => true,
					pallet_core_fellowship::Call::import_member { .. } => true,
					pallet_core_fellowship::Call::set_partial_params { .. } => true,
					pallet_core_fellowship::Call::__Ignore(..) => false,
				},
				RuntimeCall::FellowshipSalary(call) => match call {
					pallet_salary::Call::init { .. } => true,
					pallet_salary::Call::bump { .. } => true,
					pallet_salary::Call::induct { .. } => true,
					pallet_salary::Call::register { .. } => true,
					pallet_salary::Call::payout { .. } => true,
					// Pays the claimant's salary to any account.
					pallet_salary::Call::payout_other { .. } => false,
					pallet_salary::Call::check_payment { .. } => true,
					pallet_salary::Call::__Ignore(..) => false,
				},
				RuntimeCall::FellowshipTreasury(call) => match call {
					pallet_treasury::Call::spend_local { .. } => true,
					pallet_treasury::Call::remove_approval { .. } => true,
					pallet_treasury::Call::spend { .. } => true,
					pallet_treasury::Call::payout { .. } => true,
					pallet_treasury::Call::check_status { .. } => true,
					pallet_treasury::Call::void_spend { .. } => true,
					pallet_treasury::Call::__Ignore(..) => false,
				},
				RuntimeCall::AmbassadorCollective(call) => match call {
					pallet_ranked_collective::Call::add_member { .. } => true,
					pallet_ranked_collective::Call::promote_member { .. } => true,
					pallet_ranked_collective::Call::demote_member { .. } => true,
					pallet_ranked_collective::Call::remove_member { .. } => true,
					pallet_ranked_collective::Call::vote { .. } => true,
					pallet_ranked_collective::Call::cleanup_poll { .. } => true,
					pallet_ranked_collective::Call::exchange_member { .. } => true,
					pallet_ranked_collective::Call::__Ignore(..) => false,
				},
				RuntimeCall::AmbassadorReferenda(call) => match call {
					pallet_referenda::Call::submit { .. } => true,
					pallet_referenda::Call::place_decision_deposit { .. } => true,
					pallet_referenda::Call::refund_decision_deposit { .. } => true,
					pallet_referenda::Call::cancel { .. } => true,
					pallet_referenda::Call::kill { .. } => true,
					pallet_referenda::Call::nudge_referendum { .. } => true,
					pallet_referenda::Call::one_fewer_deciding { .. } => true,
					pallet_referenda::Call::refund_submission_deposit { .. } => true,
					pallet_referenda::Call::slash_submission_deposit { .. } => true,
					pallet_referenda::Call::set_metadata { .. } => true,
					pallet_referenda::Call::__Ignore(..) => false,
				},
				RuntimeCall::AmbassadorCore(call) => match call {
					pallet_core_fellowship::Call::bump { .. } => true,
					pallet_core_fellowship::Call::set_params { .. } => true,
					pallet_core_fellowship::Call::set_active { .. } => true,
					pallet_core_fellowship::Call::approve { .. } => true,
					pallet_core_fellowship::Call::induct { .. } => true,
					pallet_core_fellowship::Call::promote { .. } => true,
					pallet_core_fellowship::Call::promote_fast { .. } => true,
					pallet_core_fellowship::Call::offboard { .. } => true,
					pallet_core_fellowship::Call::submit_evidence { .. } => true,
					pallet_core_fellowship::Call::import { .. } => true,
					pallet_core_fellowship::Call::import_member { .. } => true,
					pallet_core_fellowship::Call::set_partial_params { .. } => true,
					pallet_core_fellowship::Call::__Ignore(..) => false,
				},
				RuntimeCall::AmbassadorSalary(call) => match call {
					pallet_salary::Call::init { .. } => true,
					pallet_salary::Call::bump { .. } => true,
					pallet_salary::Call::induct { .. } => true,
					pallet_salary::Call::register { .. } => true,
					pallet_salary::Call::payout { .. } => true,
					// Pays the claimant's salary to any account.
					pallet_salary::Call::payout_other { .. } => false,
					pallet_salary::Call::check_payment { .. } => true,
					pallet_salary::Call::__Ignore(..) => false,
				},
				RuntimeCall::AmbassadorTreasury(call) => match call {
					pallet_treasury::Call::spend_local { .. } => true,
					pallet_treasury::Call::remove_approval { .. } => true,
					pallet_treasury::Call::spend { .. } => true,
					pallet_treasury::Call::payout { .. } => true,
					pallet_treasury::Call::check_status { .. } => true,
					pallet_treasury::Call::void_spend { .. } => true,
					pallet_treasury::Call::__Ignore(..) => false,
				},

				// Denied: every call.
				RuntimeCall::ParachainInfo(..) => false,
				RuntimeCall::Balances(..) => false,
				RuntimeCall::XcmpQueue(..) => false,
				RuntimeCall::PolkadotXcm(..) => false,
				RuntimeCall::CumulusXcm(..) => false,
				RuntimeCall::MessageQueue(..) => false,
				RuntimeCall::Scheduler(..) => false,
				RuntimeCall::AssetRate(..) => false,
				RuntimeCall::Parameters(..) => false,
				RuntimeCall::SecretaryCollective(..) => false,
				RuntimeCall::SecretarySalary(..) => false,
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
				RuntimeCall::MessageQueue(..) => false,
				RuntimeCall::Preimage(..) => false,
				RuntimeCall::Scheduler(..) => false,
				RuntimeCall::AssetRate(..) => false,
				RuntimeCall::Parameters(..) => false,
				RuntimeCall::Alliance(..) => false,
				RuntimeCall::AllianceMotion(..) => false,
				RuntimeCall::FellowshipCollective(..) => false,
				RuntimeCall::FellowshipReferenda(..) => false,
				RuntimeCall::FellowshipCore(..) => false,
				RuntimeCall::FellowshipSalary(..) => false,
				RuntimeCall::FellowshipTreasury(..) => false,
				RuntimeCall::AmbassadorCollective(..) => false,
				RuntimeCall::AmbassadorReferenda(..) => false,
				RuntimeCall::AmbassadorCore(..) => false,
				RuntimeCall::AmbassadorSalary(..) => false,
				RuntimeCall::AmbassadorTreasury(..) => false,
				RuntimeCall::SecretaryCollective(..) => false,
				RuntimeCall::SecretarySalary(..) => false,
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
				RuntimeCall::MessageQueue(..) => false,
				RuntimeCall::Proxy(..) => false,
				RuntimeCall::Preimage(..) => false,
				RuntimeCall::Scheduler(..) => false,
				RuntimeCall::AssetRate(..) => false,
				RuntimeCall::Parameters(..) => false,
				RuntimeCall::Alliance(..) => false,
				RuntimeCall::AllianceMotion(..) => false,
				RuntimeCall::FellowshipCollective(..) => false,
				RuntimeCall::FellowshipReferenda(..) => false,
				RuntimeCall::FellowshipCore(..) => false,
				RuntimeCall::FellowshipSalary(..) => false,
				RuntimeCall::FellowshipTreasury(..) => false,
				RuntimeCall::AmbassadorCollective(..) => false,
				RuntimeCall::AmbassadorReferenda(..) => false,
				RuntimeCall::AmbassadorCore(..) => false,
				RuntimeCall::AmbassadorSalary(..) => false,
				RuntimeCall::AmbassadorTreasury(..) => false,
				RuntimeCall::SecretaryCollective(..) => false,
				RuntimeCall::SecretarySalary(..) => false,
			},
			ProxyType::Alliance => match c {
				// Allowed: every call.
				RuntimeCall::Utility(..) => true,
				RuntimeCall::Multisig(..) => true,
				RuntimeCall::Alliance(..) => true,
				RuntimeCall::AllianceMotion(..) => true,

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
				RuntimeCall::Preimage(..) => false,
				RuntimeCall::Scheduler(..) => false,
				RuntimeCall::AssetRate(..) => false,
				RuntimeCall::Parameters(..) => false,
				RuntimeCall::FellowshipCollective(..) => false,
				RuntimeCall::FellowshipReferenda(..) => false,
				RuntimeCall::FellowshipCore(..) => false,
				RuntimeCall::FellowshipSalary(..) => false,
				RuntimeCall::FellowshipTreasury(..) => false,
				RuntimeCall::AmbassadorCollective(..) => false,
				RuntimeCall::AmbassadorReferenda(..) => false,
				RuntimeCall::AmbassadorCore(..) => false,
				RuntimeCall::AmbassadorSalary(..) => false,
				RuntimeCall::AmbassadorTreasury(..) => false,
				RuntimeCall::SecretaryCollective(..) => false,
				RuntimeCall::SecretarySalary(..) => false,
			},
			ProxyType::Fellowship => match c {
				// Allowed: every call.
				RuntimeCall::Utility(..) => true,
				RuntimeCall::Multisig(..) => true,
				RuntimeCall::FellowshipCollective(..) => true,
				RuntimeCall::FellowshipReferenda(..) => true,
				RuntimeCall::FellowshipCore(..) => true,

				// Allowed: the calls marked `true`.
				RuntimeCall::FellowshipSalary(call) => match call {
					pallet_salary::Call::init { .. } => true,
					pallet_salary::Call::bump { .. } => true,
					pallet_salary::Call::induct { .. } => true,
					pallet_salary::Call::register { .. } => true,
					pallet_salary::Call::payout { .. } => true,
					// Pays the claimant's salary to any account.
					pallet_salary::Call::payout_other { .. } => false,
					pallet_salary::Call::check_payment { .. } => true,
					pallet_salary::Call::__Ignore(..) => false,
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
				RuntimeCall::Preimage(..) => false,
				RuntimeCall::Scheduler(..) => false,
				RuntimeCall::AssetRate(..) => false,
				RuntimeCall::Parameters(..) => false,
				RuntimeCall::Alliance(..) => false,
				RuntimeCall::AllianceMotion(..) => false,
				RuntimeCall::FellowshipTreasury(..) => false,
				RuntimeCall::AmbassadorCollective(..) => false,
				RuntimeCall::AmbassadorReferenda(..) => false,
				RuntimeCall::AmbassadorCore(..) => false,
				RuntimeCall::AmbassadorSalary(..) => false,
				RuntimeCall::AmbassadorTreasury(..) => false,
				RuntimeCall::SecretaryCollective(..) => false,
				RuntimeCall::SecretarySalary(..) => false,
			},
			ProxyType::Ambassador => match c {
				// Allowed: every call.
				RuntimeCall::Utility(..) => true,
				RuntimeCall::Multisig(..) => true,
				RuntimeCall::AmbassadorCollective(..) => true,
				RuntimeCall::AmbassadorReferenda(..) => true,
				RuntimeCall::AmbassadorCore(..) => true,

				// Allowed: the calls marked `true`.
				RuntimeCall::AmbassadorSalary(call) => match call {
					pallet_salary::Call::init { .. } => true,
					pallet_salary::Call::bump { .. } => true,
					pallet_salary::Call::induct { .. } => true,
					pallet_salary::Call::register { .. } => true,
					pallet_salary::Call::payout { .. } => true,
					// Pays the claimant's salary to any account.
					pallet_salary::Call::payout_other { .. } => false,
					pallet_salary::Call::check_payment { .. } => true,
					pallet_salary::Call::__Ignore(..) => false,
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
				RuntimeCall::Preimage(..) => false,
				RuntimeCall::Scheduler(..) => false,
				RuntimeCall::AssetRate(..) => false,
				RuntimeCall::Parameters(..) => false,
				RuntimeCall::Alliance(..) => false,
				RuntimeCall::AllianceMotion(..) => false,
				RuntimeCall::FellowshipCollective(..) => false,
				RuntimeCall::FellowshipReferenda(..) => false,
				RuntimeCall::FellowshipCore(..) => false,
				RuntimeCall::FellowshipSalary(..) => false,
				RuntimeCall::FellowshipTreasury(..) => false,
				RuntimeCall::AmbassadorTreasury(..) => false,
				RuntimeCall::SecretaryCollective(..) => false,
				RuntimeCall::SecretarySalary(..) => false,
			},
			ProxyType::Secretary => match c {
				// Allowed: every call.
				RuntimeCall::Utility(..) => true,
				RuntimeCall::Multisig(..) => true,
				RuntimeCall::SecretaryCollective(..) => true,

				// Allowed: the calls marked `true`.
				RuntimeCall::SecretarySalary(call) => match call {
					pallet_salary::Call::init { .. } => true,
					pallet_salary::Call::bump { .. } => true,
					pallet_salary::Call::induct { .. } => true,
					pallet_salary::Call::register { .. } => true,
					pallet_salary::Call::payout { .. } => true,
					// Pays the claimant's salary to any account.
					pallet_salary::Call::payout_other { .. } => false,
					pallet_salary::Call::check_payment { .. } => true,
					pallet_salary::Call::__Ignore(..) => false,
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
				RuntimeCall::Preimage(..) => false,
				RuntimeCall::Scheduler(..) => false,
				RuntimeCall::AssetRate(..) => false,
				RuntimeCall::Parameters(..) => false,
				RuntimeCall::Alliance(..) => false,
				RuntimeCall::AllianceMotion(..) => false,
				RuntimeCall::FellowshipCollective(..) => false,
				RuntimeCall::FellowshipReferenda(..) => false,
				RuntimeCall::FellowshipCore(..) => false,
				RuntimeCall::FellowshipSalary(..) => false,
				RuntimeCall::FellowshipTreasury(..) => false,
				RuntimeCall::AmbassadorCollective(..) => false,
				RuntimeCall::AmbassadorReferenda(..) => false,
				RuntimeCall::AmbassadorCore(..) => false,
				RuntimeCall::AmbassadorSalary(..) => false,
				RuntimeCall::AmbassadorTreasury(..) => false,
			},
			ProxyType::Track(track) => match c {
				// Allowed: the calls marked with a condition, on this proxy's track.
				RuntimeCall::FellowshipCollective(call) => match call {
					pallet_ranked_collective::Call::add_member { .. } => false,
					pallet_ranked_collective::Call::promote_member { .. } => false,
					pallet_ranked_collective::Call::demote_member { .. } => false,
					pallet_ranked_collective::Call::remove_member { .. } => false,
					pallet_ranked_collective::Call::vote { poll, .. } =>
						fellowship_track_of(*poll) == Some(*track),
					pallet_ranked_collective::Call::cleanup_poll { .. } => false,
					pallet_ranked_collective::Call::exchange_member { .. } => false,
					pallet_ranked_collective::Call::__Ignore(..) => false,
				},
				RuntimeCall::FellowshipReferenda(call) => match call {
					pallet_referenda::Call::submit { proposal_origin, .. } =>
						fellowship::tracks::TracksInfo::track_for(proposal_origin) == Ok(*track),
					pallet_referenda::Call::place_decision_deposit { index } =>
						fellowship_track_of(*index) == Some(*track),
					pallet_referenda::Call::refund_decision_deposit { .. } => false,
					pallet_referenda::Call::cancel { .. } => false,
					pallet_referenda::Call::kill { .. } => false,
					pallet_referenda::Call::nudge_referendum { .. } => false,
					pallet_referenda::Call::one_fewer_deciding { .. } => false,
					pallet_referenda::Call::refund_submission_deposit { .. } => false,
					pallet_referenda::Call::slash_submission_deposit { .. } => false,
					pallet_referenda::Call::set_metadata { .. } => false,
					pallet_referenda::Call::__Ignore(..) => false,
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
				RuntimeCall::Utility(..) => false,
				RuntimeCall::Multisig(..) => false,
				RuntimeCall::Proxy(..) => false,
				RuntimeCall::Preimage(..) => false,
				RuntimeCall::Scheduler(..) => false,
				RuntimeCall::AssetRate(..) => false,
				RuntimeCall::Parameters(..) => false,
				RuntimeCall::Alliance(..) => false,
				RuntimeCall::AllianceMotion(..) => false,
				RuntimeCall::FellowshipCore(..) => false,
				RuntimeCall::FellowshipSalary(..) => false,
				RuntimeCall::FellowshipTreasury(..) => false,
				RuntimeCall::AmbassadorCollective(..) => false,
				RuntimeCall::AmbassadorReferenda(..) => false,
				RuntimeCall::AmbassadorCore(..) => false,
				RuntimeCall::AmbassadorSalary(..) => false,
				RuntimeCall::AmbassadorTreasury(..) => false,
				RuntimeCall::SecretaryCollective(..) => false,
				RuntimeCall::SecretarySalary(..) => false,
			},
		}
	}

	fn is_superset(&self, o: &Self) -> bool {
		match (self, o) {
			(x, y) if x == y => true,
			(ProxyType::Any, _) => true,
			(_, ProxyType::Any) => false,
			// Only list proxy types whose calls are all allowed by `NonTransfer`.
			(
				ProxyType::NonTransfer,
				ProxyType::CancelProxy |
				ProxyType::Collator |
				ProxyType::Alliance |
				ProxyType::Fellowship |
				ProxyType::Ambassador |
				ProxyType::Track(_),
			) => true,
			// It allows every Fellowship referenda and voting call.
			(ProxyType::Fellowship, ProxyType::Track(_)) => true,
			_ => false,
		}
	}
}
