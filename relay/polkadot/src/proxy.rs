// Copyright (C) Parity Technologies (UK) Ltd.
// This file is part of Polkadot.

// Polkadot is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// Polkadot is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with Polkadot.  If not, see <http://www.gnu.org/licenses/>.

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

use crate::RuntimeCall;
use codec::{Decode, DecodeWithMemTracking, Encode, MaxEncodedLen};
use frame_support::traits::InstanceFilter;
use polkadot_runtime_common::{auctions, claims, crowdloan, paras_registrar, slots};
use polkadot_runtime_constants::proxy::ProxyType;

/// Transparent wrapper around the actual [`ProxyType`].
///
/// This is done to have [`ProxyType`] declared in a different crate (constants) and being able to
/// implement [`InstanceFilter`] in this crate.
#[derive(
	Copy,
	Clone,
	Eq,
	PartialEq,
	Ord,
	PartialOrd,
	Encode,
	Decode,
	DecodeWithMemTracking,
	Debug,
	MaxEncodedLen,
	Default,
)]
pub struct TransparentProxyType<T>(pub T);

impl From<TransparentProxyType<ProxyType>> for ProxyType {
	fn from(transparent_proxy_type: TransparentProxyType<ProxyType>) -> Self {
		transparent_proxy_type.0
	}
}

impl<T: scale_info::TypeInfo> scale_info::TypeInfo for TransparentProxyType<T> {
	type Identity = T::Identity;

	fn type_info() -> scale_info::Type {
		T::type_info()
	}
}

impl InstanceFilter<RuntimeCall> for TransparentProxyType<ProxyType> {
	fn filter(&self, c: &RuntimeCall) -> bool {
		match self.0 {
			ProxyType::Any => true,
			ProxyType::NonTransfer => non_transfer(c),
			ProxyType::Governance => governance(c),
			ProxyType::Staking => staking(c),
			ProxyType::CancelProxy => cancel_proxy(c),
			ProxyType::Auction => auction(c),
			ProxyType::NominationPools => nomination_pools(c),
			ProxyType::ParaRegistration => para_registration(c),
		}
	}

	fn is_superset(&self, o: &Self) -> bool {
		match (self.0, o.0) {
			(x, y) if x == y => true,
			(ProxyType::Any, _) => true,
			(_, ProxyType::Any) => false,
			// Only list proxy types whose calls are all allowed by `NonTransfer`. `Auction` and
			// `ParaRegistration` allow `Registrar` calls, which `NonTransfer` denies.
			(
				ProxyType::NonTransfer,
				ProxyType::Governance |
				ProxyType::Staking |
				ProxyType::CancelProxy |
				ProxyType::NominationPools,
			) => true,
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
		RuntimeCall::Scheduler(call) => match call {
			pallet_scheduler::Call::schedule { .. } => true,
			pallet_scheduler::Call::cancel { .. } => true,
			pallet_scheduler::Call::schedule_named { .. } => true,
			pallet_scheduler::Call::cancel_named { .. } => true,
			pallet_scheduler::Call::schedule_after { .. } => true,
			pallet_scheduler::Call::schedule_named_after { .. } => true,
			pallet_scheduler::Call::set_retry { .. } => true,
			pallet_scheduler::Call::set_retry_named { .. } => true,
			pallet_scheduler::Call::cancel_retry { .. } => true,
			pallet_scheduler::Call::cancel_retry_named { .. } => true,
			pallet_scheduler::Call::__Ignore(..) => false,
		},
		RuntimeCall::Babe(call) => match call {
			pallet_babe::Call::report_equivocation { .. } => true,
			pallet_babe::Call::report_equivocation_unsigned { .. } => true,
			pallet_babe::Call::plan_config_change { .. } => true,
			pallet_babe::Call::__Ignore(..) => false,
		},
		RuntimeCall::Timestamp(call) => match call {
			pallet_timestamp::Call::set { .. } => true,
			pallet_timestamp::Call::__Ignore(..) => false,
		},
		RuntimeCall::Indices(call) => match call {
			pallet_indices::Call::claim { .. } => true,
			pallet_indices::Call::transfer { .. } => false,
			pallet_indices::Call::free { .. } => true,
			pallet_indices::Call::force_transfer { .. } => false,
			pallet_indices::Call::freeze { .. } => true,
			pallet_indices::Call::poke_deposit { .. } => false,
			pallet_indices::Call::__Ignore(..) => false,
		},
		RuntimeCall::Staking(call) => match call {
			pallet_staking::Call::bond { .. } => true,
			pallet_staking::Call::bond_extra { .. } => true,
			pallet_staking::Call::unbond { .. } => true,
			pallet_staking::Call::withdraw_unbonded { .. } => true,
			pallet_staking::Call::validate { .. } => true,
			pallet_staking::Call::nominate { .. } => true,
			pallet_staking::Call::chill { .. } => true,
			pallet_staking::Call::set_payee { .. } => true,
			pallet_staking::Call::set_controller { .. } => true,
			pallet_staking::Call::set_validator_count { .. } => true,
			pallet_staking::Call::increase_validator_count { .. } => true,
			pallet_staking::Call::scale_validator_count { .. } => true,
			pallet_staking::Call::force_no_eras { .. } => true,
			pallet_staking::Call::force_new_era { .. } => true,
			pallet_staking::Call::set_invulnerables { .. } => true,
			pallet_staking::Call::force_unstake { .. } => true,
			pallet_staking::Call::force_new_era_always { .. } => true,
			pallet_staking::Call::cancel_deferred_slash { .. } => true,
			pallet_staking::Call::payout_stakers { .. } => true,
			pallet_staking::Call::rebond { .. } => true,
			pallet_staking::Call::reap_stash { .. } => true,
			pallet_staking::Call::kick { .. } => true,
			pallet_staking::Call::set_staking_configs { .. } => true,
			pallet_staking::Call::chill_other { .. } => true,
			pallet_staking::Call::force_apply_min_commission { .. } => true,
			pallet_staking::Call::set_min_commission { .. } => true,
			pallet_staking::Call::payout_stakers_by_page { .. } => true,
			pallet_staking::Call::update_payee { .. } => true,
			pallet_staking::Call::deprecate_controller_batch { .. } => true,
			pallet_staking::Call::restore_ledger { .. } => true,
			pallet_staking::Call::migrate_currency { .. } => true,
			pallet_staking::Call::manual_slash { .. } => true,
			pallet_staking::Call::__Ignore(..) => false,
		},
		RuntimeCall::Session(call) => match call {
			pallet_session::Call::set_keys { .. } => true,
			pallet_session::Call::purge_keys { .. } => true,
			pallet_session::Call::__Ignore(..) => false,
		},
		RuntimeCall::Grandpa(call) => match call {
			pallet_grandpa::Call::report_equivocation { .. } => true,
			pallet_grandpa::Call::report_equivocation_unsigned { .. } => true,
			pallet_grandpa::Call::note_stalled { .. } => true,
			pallet_grandpa::Call::__Ignore(..) => false,
		},
		RuntimeCall::Treasury(call) => match call {
			pallet_treasury::Call::spend_local { .. } => true,
			pallet_treasury::Call::remove_approval { .. } => true,
			pallet_treasury::Call::spend { .. } => true,
			pallet_treasury::Call::payout { .. } => true,
			pallet_treasury::Call::check_status { .. } => true,
			pallet_treasury::Call::void_spend { .. } => true,
			pallet_treasury::Call::__Ignore(..) => false,
		},
		RuntimeCall::ConvictionVoting(call) => match call {
			pallet_conviction_voting::Call::vote { .. } => true,
			pallet_conviction_voting::Call::delegate { .. } => true,
			pallet_conviction_voting::Call::undelegate { .. } => true,
			pallet_conviction_voting::Call::unlock { .. } => true,
			pallet_conviction_voting::Call::remove_vote { .. } => true,
			pallet_conviction_voting::Call::remove_other_vote { .. } => true,
			pallet_conviction_voting::Call::__Ignore(..) => false,
		},
		RuntimeCall::Referenda(call) => match call {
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
		RuntimeCall::Whitelist(call) => match call {
			pallet_whitelist::Call::whitelist_call { .. } => true,
			pallet_whitelist::Call::remove_whitelisted_call { .. } => true,
			pallet_whitelist::Call::dispatch_whitelisted_call { .. } => true,
			pallet_whitelist::Call::dispatch_whitelisted_call_with_preimage { .. } => true,
			pallet_whitelist::Call::remove_deferred_dispatch { .. } => true,
			pallet_whitelist::Call::__Ignore(..) => false,
		},
		RuntimeCall::Claims(call) => match call {
			claims::Call::claim { .. } => true,
			claims::Call::mint_claim { .. } => true,
			claims::Call::claim_attest { .. } => true,
			claims::Call::attest { .. } => true,
			claims::Call::move_claim { .. } => true,
			claims::Call::__Ignore(..) => false,
		},
		RuntimeCall::Vesting(call) => match call {
			pallet_vesting::Call::vest { .. } => true,
			pallet_vesting::Call::vest_other { .. } => true,
			pallet_vesting::Call::vested_transfer { .. } => false,
			pallet_vesting::Call::force_vested_transfer { .. } => false,
			pallet_vesting::Call::merge_schedules { .. } => false,
			pallet_vesting::Call::force_remove_vesting_schedule { .. } => false,
			pallet_vesting::Call::__Ignore(..) => false,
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
		RuntimeCall::Multisig(call) => match call {
			pallet_multisig::Call::as_multi_threshold_1 { .. } => true,
			pallet_multisig::Call::as_multi { .. } => true,
			pallet_multisig::Call::approve_as_multi { .. } => true,
			pallet_multisig::Call::cancel_as_multi { .. } => true,
			pallet_multisig::Call::poke_deposit { .. } => true,
			pallet_multisig::Call::__Ignore(..) => false,
		},
		RuntimeCall::Bounties(call) => match call {
			pallet_bounties::Call::propose_bounty { .. } => true,
			pallet_bounties::Call::approve_bounty { .. } => true,
			pallet_bounties::Call::propose_curator { .. } => true,
			pallet_bounties::Call::unassign_curator { .. } => true,
			pallet_bounties::Call::accept_curator { .. } => true,
			pallet_bounties::Call::award_bounty { .. } => true,
			pallet_bounties::Call::claim_bounty { .. } => true,
			pallet_bounties::Call::close_bounty { .. } => true,
			pallet_bounties::Call::extend_bounty_expiry { .. } => true,
			pallet_bounties::Call::approve_bounty_with_curator { .. } => true,
			pallet_bounties::Call::poke_deposit { .. } => true,
			pallet_bounties::Call::reclaim_bounty_funds { .. } => true,
			pallet_bounties::Call::__Ignore(..) => false,
		},
		RuntimeCall::ChildBounties(call) => match call {
			pallet_child_bounties::Call::add_child_bounty { .. } => true,
			pallet_child_bounties::Call::propose_curator { .. } => true,
			pallet_child_bounties::Call::accept_curator { .. } => true,
			pallet_child_bounties::Call::unassign_curator { .. } => true,
			pallet_child_bounties::Call::award_child_bounty { .. } => true,
			pallet_child_bounties::Call::claim_child_bounty { .. } => true,
			pallet_child_bounties::Call::close_child_bounty { .. } => true,
			pallet_child_bounties::Call::__Ignore(..) => false,
		},
		RuntimeCall::VoterList(call) => match call {
			pallet_bags_list::Call::rebag { .. } => true,
			pallet_bags_list::Call::put_in_front_of { .. } => true,
			pallet_bags_list::Call::put_in_front_of_other { .. } => true,
			pallet_bags_list::Call::__Ignore(..) => false,
		},
		RuntimeCall::NominationPools(call) => match call {
			pallet_nomination_pools::Call::join { .. } => true,
			pallet_nomination_pools::Call::bond_extra { .. } => true,
			pallet_nomination_pools::Call::claim_payout { .. } => true,
			pallet_nomination_pools::Call::unbond { .. } => true,
			pallet_nomination_pools::Call::pool_withdraw_unbonded { .. } => true,
			pallet_nomination_pools::Call::withdraw_unbonded { .. } => true,
			pallet_nomination_pools::Call::create { .. } => true,
			pallet_nomination_pools::Call::create_with_pool_id { .. } => true,
			pallet_nomination_pools::Call::nominate { .. } => true,
			pallet_nomination_pools::Call::set_state { .. } => true,
			pallet_nomination_pools::Call::set_metadata { .. } => true,
			pallet_nomination_pools::Call::set_configs { .. } => true,
			pallet_nomination_pools::Call::update_roles { .. } => true,
			pallet_nomination_pools::Call::chill { .. } => true,
			pallet_nomination_pools::Call::bond_extra_other { .. } => true,
			pallet_nomination_pools::Call::set_claim_permission { .. } => true,
			pallet_nomination_pools::Call::claim_payout_other { .. } => true,
			pallet_nomination_pools::Call::set_commission { .. } => true,
			pallet_nomination_pools::Call::set_commission_max { .. } => true,
			pallet_nomination_pools::Call::set_commission_change_rate { .. } => true,
			pallet_nomination_pools::Call::claim_commission { .. } => true,
			pallet_nomination_pools::Call::adjust_pool_deposit { .. } => true,
			pallet_nomination_pools::Call::set_commission_claim_permission { .. } => true,
			pallet_nomination_pools::Call::apply_slash { .. } => true,
			pallet_nomination_pools::Call::migrate_delegation { .. } => true,
			pallet_nomination_pools::Call::migrate_pool_to_delegate_stake { .. } => true,
			pallet_nomination_pools::Call::__Ignore(..) => false,
		},
		RuntimeCall::FastUnstake(call) => match call {
			pallet_fast_unstake::Call::register_fast_unstake { .. } => true,
			pallet_fast_unstake::Call::deregister { .. } => true,
			pallet_fast_unstake::Call::control { .. } => true,
			pallet_fast_unstake::Call::__Ignore(..) => false,
		},
		RuntimeCall::Slots(call) => match call {
			slots::Call::force_lease { .. } => true,
			slots::Call::clear_all_leases { .. } => true,
			slots::Call::trigger_onboard { .. } => true,
			slots::Call::__Ignore(..) => false,
		},
		RuntimeCall::Auctions(call) => match call {
			auctions::Call::new_auction { .. } => true,
			auctions::Call::bid { .. } => true,
			auctions::Call::cancel_auction { .. } => true,
			auctions::Call::__Ignore(..) => false,
		},
		RuntimeCall::Crowdloan(call) => match call {
			crowdloan::Call::create { .. } => true,
			crowdloan::Call::contribute { .. } => true,
			crowdloan::Call::withdraw { .. } => true,
			crowdloan::Call::refund { .. } => true,
			crowdloan::Call::dissolve { .. } => true,
			crowdloan::Call::edit { .. } => true,
			crowdloan::Call::add_memo { .. } => true,
			crowdloan::Call::poke { .. } => true,
			crowdloan::Call::contribute_all { .. } => true,
			crowdloan::Call::__Ignore(..) => false,
		},

		// Pallets without allowed calls. Calls they get in the future are denied as well.
		RuntimeCall::Preimage(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::StakingAhClient(..) => false,
		RuntimeCall::Parameters(..) => false,
		RuntimeCall::Configuration(..) => false,
		RuntimeCall::ParasShared(..) => false,
		RuntimeCall::ParaInclusion(..) => false,
		RuntimeCall::ParaInherent(..) => false,
		RuntimeCall::Paras(..) => false,
		RuntimeCall::Initializer(..) => false,
		RuntimeCall::Hrmp(..) => false,
		RuntimeCall::ParasDisputes(..) => false,
		RuntimeCall::ParasSlashing(..) => false,
		RuntimeCall::OnDemand(..) => false,
		RuntimeCall::Registrar(..) => false,
		RuntimeCall::Coretime(..) => false,
		RuntimeCall::XcmPallet(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::AssetRate(..) => false,
		RuntimeCall::MultiBlockMigrations(..) => false,
		RuntimeCall::Beefy(..) => false,
		#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
		RuntimeCall::Rc2Migrator(..) => false,
	}
}

/// Filter of [`ProxyType::Governance`].
fn governance(c: &RuntimeCall) -> bool {
	match c {
		// Pallets with allowed calls: every call is listed.
		RuntimeCall::Treasury(call) => match call {
			pallet_treasury::Call::spend_local { .. } => true,
			pallet_treasury::Call::remove_approval { .. } => true,
			pallet_treasury::Call::spend { .. } => true,
			pallet_treasury::Call::payout { .. } => true,
			pallet_treasury::Call::check_status { .. } => true,
			pallet_treasury::Call::void_spend { .. } => true,
			pallet_treasury::Call::__Ignore(..) => false,
		},
		RuntimeCall::ConvictionVoting(call) => match call {
			pallet_conviction_voting::Call::vote { .. } => true,
			pallet_conviction_voting::Call::delegate { .. } => true,
			pallet_conviction_voting::Call::undelegate { .. } => true,
			pallet_conviction_voting::Call::unlock { .. } => true,
			pallet_conviction_voting::Call::remove_vote { .. } => true,
			pallet_conviction_voting::Call::remove_other_vote { .. } => true,
			pallet_conviction_voting::Call::__Ignore(..) => false,
		},
		RuntimeCall::Referenda(call) => match call {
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
		RuntimeCall::Whitelist(call) => match call {
			pallet_whitelist::Call::whitelist_call { .. } => true,
			pallet_whitelist::Call::remove_whitelisted_call { .. } => true,
			pallet_whitelist::Call::dispatch_whitelisted_call { .. } => true,
			pallet_whitelist::Call::dispatch_whitelisted_call_with_preimage { .. } => true,
			pallet_whitelist::Call::remove_deferred_dispatch { .. } => true,
			pallet_whitelist::Call::__Ignore(..) => false,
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
		RuntimeCall::Bounties(call) => match call {
			pallet_bounties::Call::propose_bounty { .. } => true,
			pallet_bounties::Call::approve_bounty { .. } => true,
			pallet_bounties::Call::propose_curator { .. } => true,
			pallet_bounties::Call::unassign_curator { .. } => true,
			pallet_bounties::Call::accept_curator { .. } => true,
			pallet_bounties::Call::award_bounty { .. } => true,
			pallet_bounties::Call::claim_bounty { .. } => true,
			pallet_bounties::Call::close_bounty { .. } => true,
			pallet_bounties::Call::extend_bounty_expiry { .. } => true,
			pallet_bounties::Call::approve_bounty_with_curator { .. } => true,
			pallet_bounties::Call::poke_deposit { .. } => true,
			pallet_bounties::Call::reclaim_bounty_funds { .. } => true,
			pallet_bounties::Call::__Ignore(..) => false,
		},
		RuntimeCall::ChildBounties(call) => match call {
			pallet_child_bounties::Call::add_child_bounty { .. } => true,
			pallet_child_bounties::Call::propose_curator { .. } => true,
			pallet_child_bounties::Call::accept_curator { .. } => true,
			pallet_child_bounties::Call::unassign_curator { .. } => true,
			pallet_child_bounties::Call::award_child_bounty { .. } => true,
			pallet_child_bounties::Call::claim_child_bounty { .. } => true,
			pallet_child_bounties::Call::close_child_bounty { .. } => true,
			pallet_child_bounties::Call::__Ignore(..) => false,
		},

		// Pallets without allowed calls. Calls they get in the future are denied as well.
		RuntimeCall::System(..) => false,
		RuntimeCall::Scheduler(..) => false,
		RuntimeCall::Preimage(..) => false,
		RuntimeCall::Babe(..) => false,
		RuntimeCall::Timestamp(..) => false,
		RuntimeCall::Indices(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::Staking(..) => false,
		RuntimeCall::Session(..) => false,
		RuntimeCall::Grandpa(..) => false,
		RuntimeCall::Claims(..) => false,
		RuntimeCall::Vesting(..) => false,
		RuntimeCall::Proxy(..) => false,
		RuntimeCall::Multisig(..) => false,
		RuntimeCall::VoterList(..) => false,
		RuntimeCall::NominationPools(..) => false,
		RuntimeCall::FastUnstake(..) => false,
		RuntimeCall::StakingAhClient(..) => false,
		RuntimeCall::Parameters(..) => false,
		RuntimeCall::Configuration(..) => false,
		RuntimeCall::ParasShared(..) => false,
		RuntimeCall::ParaInclusion(..) => false,
		RuntimeCall::ParaInherent(..) => false,
		RuntimeCall::Paras(..) => false,
		RuntimeCall::Initializer(..) => false,
		RuntimeCall::Hrmp(..) => false,
		RuntimeCall::ParasDisputes(..) => false,
		RuntimeCall::ParasSlashing(..) => false,
		RuntimeCall::OnDemand(..) => false,
		RuntimeCall::Registrar(..) => false,
		RuntimeCall::Slots(..) => false,
		RuntimeCall::Auctions(..) => false,
		RuntimeCall::Crowdloan(..) => false,
		RuntimeCall::Coretime(..) => false,
		RuntimeCall::XcmPallet(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::AssetRate(..) => false,
		RuntimeCall::MultiBlockMigrations(..) => false,
		RuntimeCall::Beefy(..) => false,
		#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
		RuntimeCall::Rc2Migrator(..) => false,
	}
}

/// Filter of [`ProxyType::Staking`].
fn staking(c: &RuntimeCall) -> bool {
	match c {
		// Pallets with allowed calls: every call is listed.
		RuntimeCall::Staking(call) => match call {
			pallet_staking::Call::bond { .. } => true,
			pallet_staking::Call::bond_extra { .. } => true,
			pallet_staking::Call::unbond { .. } => true,
			pallet_staking::Call::withdraw_unbonded { .. } => true,
			pallet_staking::Call::validate { .. } => true,
			pallet_staking::Call::nominate { .. } => true,
			pallet_staking::Call::chill { .. } => true,
			pallet_staking::Call::set_payee { .. } => true,
			pallet_staking::Call::set_controller { .. } => true,
			pallet_staking::Call::set_validator_count { .. } => true,
			pallet_staking::Call::increase_validator_count { .. } => true,
			pallet_staking::Call::scale_validator_count { .. } => true,
			pallet_staking::Call::force_no_eras { .. } => true,
			pallet_staking::Call::force_new_era { .. } => true,
			pallet_staking::Call::set_invulnerables { .. } => true,
			pallet_staking::Call::force_unstake { .. } => true,
			pallet_staking::Call::force_new_era_always { .. } => true,
			pallet_staking::Call::cancel_deferred_slash { .. } => true,
			pallet_staking::Call::payout_stakers { .. } => true,
			pallet_staking::Call::rebond { .. } => true,
			pallet_staking::Call::reap_stash { .. } => true,
			pallet_staking::Call::kick { .. } => true,
			pallet_staking::Call::set_staking_configs { .. } => true,
			pallet_staking::Call::chill_other { .. } => true,
			pallet_staking::Call::force_apply_min_commission { .. } => true,
			pallet_staking::Call::set_min_commission { .. } => true,
			pallet_staking::Call::payout_stakers_by_page { .. } => true,
			pallet_staking::Call::update_payee { .. } => true,
			pallet_staking::Call::deprecate_controller_batch { .. } => true,
			pallet_staking::Call::restore_ledger { .. } => true,
			pallet_staking::Call::migrate_currency { .. } => true,
			pallet_staking::Call::manual_slash { .. } => true,
			pallet_staking::Call::__Ignore(..) => false,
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
		RuntimeCall::VoterList(call) => match call {
			pallet_bags_list::Call::rebag { .. } => true,
			pallet_bags_list::Call::put_in_front_of { .. } => true,
			pallet_bags_list::Call::put_in_front_of_other { .. } => true,
			pallet_bags_list::Call::__Ignore(..) => false,
		},
		RuntimeCall::NominationPools(call) => match call {
			pallet_nomination_pools::Call::join { .. } => true,
			pallet_nomination_pools::Call::bond_extra { .. } => true,
			pallet_nomination_pools::Call::claim_payout { .. } => true,
			pallet_nomination_pools::Call::unbond { .. } => true,
			pallet_nomination_pools::Call::pool_withdraw_unbonded { .. } => true,
			pallet_nomination_pools::Call::withdraw_unbonded { .. } => true,
			pallet_nomination_pools::Call::create { .. } => true,
			pallet_nomination_pools::Call::create_with_pool_id { .. } => true,
			pallet_nomination_pools::Call::nominate { .. } => true,
			pallet_nomination_pools::Call::set_state { .. } => true,
			pallet_nomination_pools::Call::set_metadata { .. } => true,
			pallet_nomination_pools::Call::set_configs { .. } => true,
			pallet_nomination_pools::Call::update_roles { .. } => true,
			pallet_nomination_pools::Call::chill { .. } => true,
			pallet_nomination_pools::Call::bond_extra_other { .. } => true,
			pallet_nomination_pools::Call::set_claim_permission { .. } => true,
			pallet_nomination_pools::Call::claim_payout_other { .. } => true,
			pallet_nomination_pools::Call::set_commission { .. } => true,
			pallet_nomination_pools::Call::set_commission_max { .. } => true,
			pallet_nomination_pools::Call::set_commission_change_rate { .. } => true,
			pallet_nomination_pools::Call::claim_commission { .. } => true,
			pallet_nomination_pools::Call::adjust_pool_deposit { .. } => true,
			pallet_nomination_pools::Call::set_commission_claim_permission { .. } => true,
			pallet_nomination_pools::Call::apply_slash { .. } => true,
			pallet_nomination_pools::Call::migrate_delegation { .. } => true,
			pallet_nomination_pools::Call::migrate_pool_to_delegate_stake { .. } => true,
			pallet_nomination_pools::Call::__Ignore(..) => false,
		},
		RuntimeCall::FastUnstake(call) => match call {
			pallet_fast_unstake::Call::register_fast_unstake { .. } => true,
			pallet_fast_unstake::Call::deregister { .. } => true,
			pallet_fast_unstake::Call::control { .. } => true,
			pallet_fast_unstake::Call::__Ignore(..) => false,
		},

		// Pallets without allowed calls. Calls they get in the future are denied as well.
		RuntimeCall::System(..) => false,
		RuntimeCall::Scheduler(..) => false,
		RuntimeCall::Preimage(..) => false,
		RuntimeCall::Babe(..) => false,
		RuntimeCall::Timestamp(..) => false,
		RuntimeCall::Indices(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::Grandpa(..) => false,
		RuntimeCall::Treasury(..) => false,
		RuntimeCall::ConvictionVoting(..) => false,
		RuntimeCall::Referenda(..) => false,
		RuntimeCall::Whitelist(..) => false,
		RuntimeCall::Claims(..) => false,
		RuntimeCall::Vesting(..) => false,
		RuntimeCall::Proxy(..) => false,
		RuntimeCall::Multisig(..) => false,
		RuntimeCall::Bounties(..) => false,
		RuntimeCall::ChildBounties(..) => false,
		RuntimeCall::StakingAhClient(..) => false,
		RuntimeCall::Parameters(..) => false,
		RuntimeCall::Configuration(..) => false,
		RuntimeCall::ParasShared(..) => false,
		RuntimeCall::ParaInclusion(..) => false,
		RuntimeCall::ParaInherent(..) => false,
		RuntimeCall::Paras(..) => false,
		RuntimeCall::Initializer(..) => false,
		RuntimeCall::Hrmp(..) => false,
		RuntimeCall::ParasDisputes(..) => false,
		RuntimeCall::ParasSlashing(..) => false,
		RuntimeCall::OnDemand(..) => false,
		RuntimeCall::Registrar(..) => false,
		RuntimeCall::Slots(..) => false,
		RuntimeCall::Auctions(..) => false,
		RuntimeCall::Crowdloan(..) => false,
		RuntimeCall::Coretime(..) => false,
		RuntimeCall::XcmPallet(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::AssetRate(..) => false,
		RuntimeCall::MultiBlockMigrations(..) => false,
		RuntimeCall::Beefy(..) => false,
		#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
		RuntimeCall::Rc2Migrator(..) => false,
	}
}

/// Filter of [`ProxyType::CancelProxy`].
fn cancel_proxy(c: &RuntimeCall) -> bool {
	match c {
		// Pallets with allowed calls: every call is listed.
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
		RuntimeCall::Multisig(call) => match call {
			pallet_multisig::Call::as_multi_threshold_1 { .. } => true,
			pallet_multisig::Call::as_multi { .. } => true,
			pallet_multisig::Call::approve_as_multi { .. } => true,
			pallet_multisig::Call::cancel_as_multi { .. } => true,
			pallet_multisig::Call::poke_deposit { .. } => true,
			pallet_multisig::Call::__Ignore(..) => false,
		},

		// Pallets without allowed calls. Calls they get in the future are denied as well.
		RuntimeCall::System(..) => false,
		RuntimeCall::Scheduler(..) => false,
		RuntimeCall::Preimage(..) => false,
		RuntimeCall::Babe(..) => false,
		RuntimeCall::Timestamp(..) => false,
		RuntimeCall::Indices(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::Staking(..) => false,
		RuntimeCall::Session(..) => false,
		RuntimeCall::Grandpa(..) => false,
		RuntimeCall::Treasury(..) => false,
		RuntimeCall::ConvictionVoting(..) => false,
		RuntimeCall::Referenda(..) => false,
		RuntimeCall::Whitelist(..) => false,
		RuntimeCall::Claims(..) => false,
		RuntimeCall::Vesting(..) => false,
		RuntimeCall::Bounties(..) => false,
		RuntimeCall::ChildBounties(..) => false,
		RuntimeCall::VoterList(..) => false,
		RuntimeCall::NominationPools(..) => false,
		RuntimeCall::FastUnstake(..) => false,
		RuntimeCall::StakingAhClient(..) => false,
		RuntimeCall::Parameters(..) => false,
		RuntimeCall::Configuration(..) => false,
		RuntimeCall::ParasShared(..) => false,
		RuntimeCall::ParaInclusion(..) => false,
		RuntimeCall::ParaInherent(..) => false,
		RuntimeCall::Paras(..) => false,
		RuntimeCall::Initializer(..) => false,
		RuntimeCall::Hrmp(..) => false,
		RuntimeCall::ParasDisputes(..) => false,
		RuntimeCall::ParasSlashing(..) => false,
		RuntimeCall::OnDemand(..) => false,
		RuntimeCall::Registrar(..) => false,
		RuntimeCall::Slots(..) => false,
		RuntimeCall::Auctions(..) => false,
		RuntimeCall::Crowdloan(..) => false,
		RuntimeCall::Coretime(..) => false,
		RuntimeCall::XcmPallet(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::AssetRate(..) => false,
		RuntimeCall::MultiBlockMigrations(..) => false,
		RuntimeCall::Beefy(..) => false,
		#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
		RuntimeCall::Rc2Migrator(..) => false,
	}
}

/// Filter of [`ProxyType::Auction`].
fn auction(c: &RuntimeCall) -> bool {
	match c {
		// Pallets with allowed calls: every call is listed.
		RuntimeCall::Registrar(call) => match call {
			paras_registrar::Call::register { .. } => true,
			paras_registrar::Call::force_register { .. } => true,
			paras_registrar::Call::deregister { .. } => true,
			paras_registrar::Call::swap { .. } => true,
			paras_registrar::Call::remove_lock { .. } => true,
			paras_registrar::Call::reserve { .. } => true,
			paras_registrar::Call::add_lock { .. } => true,
			paras_registrar::Call::schedule_code_upgrade { .. } => true,
			paras_registrar::Call::set_current_head { .. } => true,
			paras_registrar::Call::__Ignore(..) => false,
		},
		RuntimeCall::Slots(call) => match call {
			slots::Call::force_lease { .. } => true,
			slots::Call::clear_all_leases { .. } => true,
			slots::Call::trigger_onboard { .. } => true,
			slots::Call::__Ignore(..) => false,
		},
		RuntimeCall::Auctions(call) => match call {
			auctions::Call::new_auction { .. } => true,
			auctions::Call::bid { .. } => true,
			auctions::Call::cancel_auction { .. } => true,
			auctions::Call::__Ignore(..) => false,
		},
		RuntimeCall::Crowdloan(call) => match call {
			crowdloan::Call::create { .. } => true,
			crowdloan::Call::contribute { .. } => true,
			crowdloan::Call::withdraw { .. } => true,
			crowdloan::Call::refund { .. } => true,
			crowdloan::Call::dissolve { .. } => true,
			crowdloan::Call::edit { .. } => true,
			crowdloan::Call::add_memo { .. } => true,
			crowdloan::Call::poke { .. } => true,
			crowdloan::Call::contribute_all { .. } => true,
			crowdloan::Call::__Ignore(..) => false,
		},

		// Pallets without allowed calls. Calls they get in the future are denied as well.
		RuntimeCall::System(..) => false,
		RuntimeCall::Scheduler(..) => false,
		RuntimeCall::Preimage(..) => false,
		RuntimeCall::Babe(..) => false,
		RuntimeCall::Timestamp(..) => false,
		RuntimeCall::Indices(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::Staking(..) => false,
		RuntimeCall::Session(..) => false,
		RuntimeCall::Grandpa(..) => false,
		RuntimeCall::Treasury(..) => false,
		RuntimeCall::ConvictionVoting(..) => false,
		RuntimeCall::Referenda(..) => false,
		RuntimeCall::Whitelist(..) => false,
		RuntimeCall::Claims(..) => false,
		RuntimeCall::Vesting(..) => false,
		RuntimeCall::Utility(..) => false,
		RuntimeCall::Proxy(..) => false,
		RuntimeCall::Multisig(..) => false,
		RuntimeCall::Bounties(..) => false,
		RuntimeCall::ChildBounties(..) => false,
		RuntimeCall::VoterList(..) => false,
		RuntimeCall::NominationPools(..) => false,
		RuntimeCall::FastUnstake(..) => false,
		RuntimeCall::StakingAhClient(..) => false,
		RuntimeCall::Parameters(..) => false,
		RuntimeCall::Configuration(..) => false,
		RuntimeCall::ParasShared(..) => false,
		RuntimeCall::ParaInclusion(..) => false,
		RuntimeCall::ParaInherent(..) => false,
		RuntimeCall::Paras(..) => false,
		RuntimeCall::Initializer(..) => false,
		RuntimeCall::Hrmp(..) => false,
		RuntimeCall::ParasDisputes(..) => false,
		RuntimeCall::ParasSlashing(..) => false,
		RuntimeCall::OnDemand(..) => false,
		RuntimeCall::Coretime(..) => false,
		RuntimeCall::XcmPallet(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::AssetRate(..) => false,
		RuntimeCall::MultiBlockMigrations(..) => false,
		RuntimeCall::Beefy(..) => false,
		#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
		RuntimeCall::Rc2Migrator(..) => false,
	}
}

/// Filter of [`ProxyType::NominationPools`].
fn nomination_pools(c: &RuntimeCall) -> bool {
	match c {
		// Pallets with allowed calls: every call is listed.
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
		RuntimeCall::NominationPools(call) => match call {
			pallet_nomination_pools::Call::join { .. } => true,
			pallet_nomination_pools::Call::bond_extra { .. } => true,
			pallet_nomination_pools::Call::claim_payout { .. } => true,
			pallet_nomination_pools::Call::unbond { .. } => true,
			pallet_nomination_pools::Call::pool_withdraw_unbonded { .. } => true,
			pallet_nomination_pools::Call::withdraw_unbonded { .. } => true,
			pallet_nomination_pools::Call::create { .. } => true,
			pallet_nomination_pools::Call::create_with_pool_id { .. } => true,
			pallet_nomination_pools::Call::nominate { .. } => true,
			pallet_nomination_pools::Call::set_state { .. } => true,
			pallet_nomination_pools::Call::set_metadata { .. } => true,
			pallet_nomination_pools::Call::set_configs { .. } => true,
			pallet_nomination_pools::Call::update_roles { .. } => true,
			pallet_nomination_pools::Call::chill { .. } => true,
			pallet_nomination_pools::Call::bond_extra_other { .. } => true,
			pallet_nomination_pools::Call::set_claim_permission { .. } => true,
			pallet_nomination_pools::Call::claim_payout_other { .. } => true,
			pallet_nomination_pools::Call::set_commission { .. } => true,
			pallet_nomination_pools::Call::set_commission_max { .. } => true,
			pallet_nomination_pools::Call::set_commission_change_rate { .. } => true,
			pallet_nomination_pools::Call::claim_commission { .. } => true,
			pallet_nomination_pools::Call::adjust_pool_deposit { .. } => true,
			pallet_nomination_pools::Call::set_commission_claim_permission { .. } => true,
			pallet_nomination_pools::Call::apply_slash { .. } => true,
			pallet_nomination_pools::Call::migrate_delegation { .. } => true,
			pallet_nomination_pools::Call::migrate_pool_to_delegate_stake { .. } => true,
			pallet_nomination_pools::Call::__Ignore(..) => false,
		},

		// Pallets without allowed calls. Calls they get in the future are denied as well.
		RuntimeCall::System(..) => false,
		RuntimeCall::Scheduler(..) => false,
		RuntimeCall::Preimage(..) => false,
		RuntimeCall::Babe(..) => false,
		RuntimeCall::Timestamp(..) => false,
		RuntimeCall::Indices(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::Staking(..) => false,
		RuntimeCall::Session(..) => false,
		RuntimeCall::Grandpa(..) => false,
		RuntimeCall::Treasury(..) => false,
		RuntimeCall::ConvictionVoting(..) => false,
		RuntimeCall::Referenda(..) => false,
		RuntimeCall::Whitelist(..) => false,
		RuntimeCall::Claims(..) => false,
		RuntimeCall::Vesting(..) => false,
		RuntimeCall::Proxy(..) => false,
		RuntimeCall::Multisig(..) => false,
		RuntimeCall::Bounties(..) => false,
		RuntimeCall::ChildBounties(..) => false,
		RuntimeCall::VoterList(..) => false,
		RuntimeCall::FastUnstake(..) => false,
		RuntimeCall::StakingAhClient(..) => false,
		RuntimeCall::Parameters(..) => false,
		RuntimeCall::Configuration(..) => false,
		RuntimeCall::ParasShared(..) => false,
		RuntimeCall::ParaInclusion(..) => false,
		RuntimeCall::ParaInherent(..) => false,
		RuntimeCall::Paras(..) => false,
		RuntimeCall::Initializer(..) => false,
		RuntimeCall::Hrmp(..) => false,
		RuntimeCall::ParasDisputes(..) => false,
		RuntimeCall::ParasSlashing(..) => false,
		RuntimeCall::OnDemand(..) => false,
		RuntimeCall::Registrar(..) => false,
		RuntimeCall::Slots(..) => false,
		RuntimeCall::Auctions(..) => false,
		RuntimeCall::Crowdloan(..) => false,
		RuntimeCall::Coretime(..) => false,
		RuntimeCall::XcmPallet(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::AssetRate(..) => false,
		RuntimeCall::MultiBlockMigrations(..) => false,
		RuntimeCall::Beefy(..) => false,
		#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
		RuntimeCall::Rc2Migrator(..) => false,
	}
}

/// Filter of [`ProxyType::ParaRegistration`].
fn para_registration(c: &RuntimeCall) -> bool {
	match c {
		// Pallets with allowed calls: every call is listed.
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
			pallet_proxy::Call::add_proxy { .. } => false,
			pallet_proxy::Call::remove_proxy { .. } => true,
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
		RuntimeCall::Registrar(call) => match call {
			paras_registrar::Call::register { .. } => true,
			paras_registrar::Call::force_register { .. } => false,
			paras_registrar::Call::deregister { .. } => false,
			paras_registrar::Call::swap { .. } => false,
			paras_registrar::Call::remove_lock { .. } => false,
			paras_registrar::Call::reserve { .. } => true,
			paras_registrar::Call::add_lock { .. } => false,
			paras_registrar::Call::schedule_code_upgrade { .. } => false,
			paras_registrar::Call::set_current_head { .. } => false,
			paras_registrar::Call::__Ignore(..) => false,
		},

		// Pallets without allowed calls. Calls they get in the future are denied as well.
		RuntimeCall::System(..) => false,
		RuntimeCall::Scheduler(..) => false,
		RuntimeCall::Preimage(..) => false,
		RuntimeCall::Babe(..) => false,
		RuntimeCall::Timestamp(..) => false,
		RuntimeCall::Indices(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::Staking(..) => false,
		RuntimeCall::Session(..) => false,
		RuntimeCall::Grandpa(..) => false,
		RuntimeCall::Treasury(..) => false,
		RuntimeCall::ConvictionVoting(..) => false,
		RuntimeCall::Referenda(..) => false,
		RuntimeCall::Whitelist(..) => false,
		RuntimeCall::Claims(..) => false,
		RuntimeCall::Vesting(..) => false,
		RuntimeCall::Multisig(..) => false,
		RuntimeCall::Bounties(..) => false,
		RuntimeCall::ChildBounties(..) => false,
		RuntimeCall::VoterList(..) => false,
		RuntimeCall::NominationPools(..) => false,
		RuntimeCall::FastUnstake(..) => false,
		RuntimeCall::StakingAhClient(..) => false,
		RuntimeCall::Parameters(..) => false,
		RuntimeCall::Configuration(..) => false,
		RuntimeCall::ParasShared(..) => false,
		RuntimeCall::ParaInclusion(..) => false,
		RuntimeCall::ParaInherent(..) => false,
		RuntimeCall::Paras(..) => false,
		RuntimeCall::Initializer(..) => false,
		RuntimeCall::Hrmp(..) => false,
		RuntimeCall::ParasDisputes(..) => false,
		RuntimeCall::ParasSlashing(..) => false,
		RuntimeCall::OnDemand(..) => false,
		RuntimeCall::Slots(..) => false,
		RuntimeCall::Auctions(..) => false,
		RuntimeCall::Crowdloan(..) => false,
		RuntimeCall::Coretime(..) => false,
		RuntimeCall::XcmPallet(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::AssetRate(..) => false,
		RuntimeCall::MultiBlockMigrations(..) => false,
		RuntimeCall::Beefy(..) => false,
		#[cfg(all(feature = "ahm-v2", not(feature = "on-chain-release-build")))]
		RuntimeCall::Rc2Migrator(..) => false,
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
