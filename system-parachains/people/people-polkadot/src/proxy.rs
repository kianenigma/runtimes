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
			ProxyType::CancelProxy => cancel_proxy(c),
			ProxyType::Identity => identity(c),
			ProxyType::IdentityJudgement => identity_judgement(c),
			ProxyType::Collator => collator(c),
			ProxyType::Staking => staking(c),
			ProxyType::StakingOperator => staking_operator(c),
		}
	}

	fn is_superset(&self, o: &Self) -> bool {
		match (self, o) {
			(x, y) if x == y => true,
			(ProxyType::Any, _) => true,
			(_, ProxyType::Any) => false,
			(ProxyType::Identity, ProxyType::IdentityJudgement) => true,
			(ProxyType::NonTransfer, ProxyType::IdentityJudgement) => true,
			(ProxyType::NonTransfer, ProxyType::Collator) => true,
			(ProxyType::NonTransfer, ProxyType::Staking | ProxyType::StakingOperator) => true,
			(ProxyType::Staking, ProxyType::StakingOperator) => true,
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
		RuntimeCall::Identity(call) => match call {
			pallet_identity::Call::add_registrar { .. } => true,
			pallet_identity::Call::remove_registrar { .. } => false,
			pallet_identity::Call::set_identity { .. } => true,
			// Takes and repatriates deposits from the proxied account.
			pallet_identity::Call::set_subs { .. } => false,
			pallet_identity::Call::clear_identity { .. } => true,
			// Puts up a deposit to transfer to a registrar.
			pallet_identity::Call::request_judgement { .. } => false,
			pallet_identity::Call::cancel_request { .. } => true,
			pallet_identity::Call::set_fee { .. } => true,
			pallet_identity::Call::set_account_id { .. } => true,
			pallet_identity::Call::set_fields { .. } => true,
			pallet_identity::Call::provide_judgement { .. } => true,
			pallet_identity::Call::kill_identity { .. } => true,
			// Takes and repatriates deposits from the proxied account.
			pallet_identity::Call::add_sub { .. } => false,
			pallet_identity::Call::rename_sub { .. } => true,
			pallet_identity::Call::remove_sub { .. } => true,
			pallet_identity::Call::quit_sub { .. } => true,
			pallet_identity::Call::add_username_authority { .. } => true,
			pallet_identity::Call::remove_username_authority { .. } => true,
			pallet_identity::Call::set_username_for { .. } => true,
			pallet_identity::Call::accept_username { .. } => true,
			pallet_identity::Call::remove_expired_approval { .. } => true,
			pallet_identity::Call::set_primary_username { .. } => true,
			pallet_identity::Call::unbind_username { .. } => false,
			pallet_identity::Call::remove_username { .. } => false,
			pallet_identity::Call::kill_username { .. } => false,
			pallet_identity::Call::__Ignore(..) => false,
		},

		// Pallets without allowed calls. Calls they get in the future are denied as well.
		RuntimeCall::ParachainInfo(..) => false,
		RuntimeCall::MultiBlockMigrations(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::Assets(..) => false,
		RuntimeCall::AssetRate(..) => false,
		RuntimeCall::OriginRestriction(..) => false,
		RuntimeCall::AssetConversion(..) => false,
		RuntimeCall::PoolAssets(..) => false,
		RuntimeCall::ValidatorCollators(..) => false,
		RuntimeCall::XcmpQueue(..) => false,
		RuntimeCall::PolkadotXcm(..) => false,
		RuntimeCall::CumulusXcm(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::People(..) => false,
		RuntimeCall::Game(..) => false,
		RuntimeCall::Score(..) => false,
		RuntimeCall::NftCredits(..) => false,
		RuntimeCall::DummyDim(..) => false,
		RuntimeCall::PeopleLite(..) => false,
		RuntimeCall::Resources(..) => false,
		RuntimeCall::ChunksManager(..) => false,
		RuntimeCall::Members(..) => false,
		RuntimeCall::Coinage(..) => false,
		RuntimeCall::MembersNotifier(..) => false,
		RuntimeCall::Airdrop(..) => false,
		RuntimeCall::Honour(..) => false,
		RuntimeCall::PeopleAirdrops(..) => false,
		RuntimeCall::Parameters(..) => false,
		RuntimeCall::NetworkSuffix(..) => false,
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
		RuntimeCall::Multisig(call) => match call {
			pallet_multisig::Call::as_multi_threshold_1 { .. } => true,
			pallet_multisig::Call::as_multi { .. } => true,
			pallet_multisig::Call::approve_as_multi { .. } => true,
			pallet_multisig::Call::cancel_as_multi { .. } => true,
			pallet_multisig::Call::poke_deposit { .. } => true,
			pallet_multisig::Call::__Ignore(..) => false,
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

		// Pallets without allowed calls. Calls they get in the future are denied as well.
		RuntimeCall::System(..) => false,
		RuntimeCall::ParachainSystem(..) => false,
		RuntimeCall::Timestamp(..) => false,
		RuntimeCall::ParachainInfo(..) => false,
		RuntimeCall::MultiBlockMigrations(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::Assets(..) => false,
		RuntimeCall::AssetRate(..) => false,
		RuntimeCall::OriginRestriction(..) => false,
		RuntimeCall::AssetConversion(..) => false,
		RuntimeCall::PoolAssets(..) => false,
		RuntimeCall::CollatorSelection(..) => false,
		RuntimeCall::Session(..) => false,
		RuntimeCall::ValidatorCollators(..) => false,
		RuntimeCall::XcmpQueue(..) => false,
		RuntimeCall::PolkadotXcm(..) => false,
		RuntimeCall::CumulusXcm(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::Identity(..) => false,
		RuntimeCall::People(..) => false,
		RuntimeCall::Game(..) => false,
		RuntimeCall::Score(..) => false,
		RuntimeCall::NftCredits(..) => false,
		RuntimeCall::DummyDim(..) => false,
		RuntimeCall::PeopleLite(..) => false,
		RuntimeCall::Resources(..) => false,
		RuntimeCall::ChunksManager(..) => false,
		RuntimeCall::Members(..) => false,
		RuntimeCall::Coinage(..) => false,
		RuntimeCall::MembersNotifier(..) => false,
		RuntimeCall::Airdrop(..) => false,
		RuntimeCall::Honour(..) => false,
		RuntimeCall::PeopleAirdrops(..) => false,
		RuntimeCall::Parameters(..) => false,
		RuntimeCall::NetworkSuffix(..) => false,
	}
}

/// Filter of [`ProxyType::Identity`].
fn identity(c: &RuntimeCall) -> bool {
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
		RuntimeCall::Multisig(call) => match call {
			pallet_multisig::Call::as_multi_threshold_1 { .. } => true,
			pallet_multisig::Call::as_multi { .. } => true,
			pallet_multisig::Call::approve_as_multi { .. } => true,
			pallet_multisig::Call::cancel_as_multi { .. } => true,
			pallet_multisig::Call::poke_deposit { .. } => true,
			pallet_multisig::Call::__Ignore(..) => false,
		},
		RuntimeCall::Identity(call) => match call {
			pallet_identity::Call::add_registrar { .. } => true,
			pallet_identity::Call::remove_registrar { .. } => true,
			pallet_identity::Call::set_identity { .. } => true,
			pallet_identity::Call::set_subs { .. } => true,
			pallet_identity::Call::clear_identity { .. } => true,
			pallet_identity::Call::request_judgement { .. } => true,
			pallet_identity::Call::cancel_request { .. } => true,
			pallet_identity::Call::set_fee { .. } => true,
			pallet_identity::Call::set_account_id { .. } => true,
			pallet_identity::Call::set_fields { .. } => true,
			pallet_identity::Call::provide_judgement { .. } => true,
			pallet_identity::Call::kill_identity { .. } => true,
			pallet_identity::Call::add_sub { .. } => true,
			pallet_identity::Call::rename_sub { .. } => true,
			pallet_identity::Call::remove_sub { .. } => true,
			pallet_identity::Call::quit_sub { .. } => true,
			pallet_identity::Call::add_username_authority { .. } => true,
			pallet_identity::Call::remove_username_authority { .. } => true,
			pallet_identity::Call::set_username_for { .. } => true,
			pallet_identity::Call::accept_username { .. } => true,
			pallet_identity::Call::remove_expired_approval { .. } => true,
			pallet_identity::Call::set_primary_username { .. } => true,
			pallet_identity::Call::unbind_username { .. } => true,
			pallet_identity::Call::remove_username { .. } => true,
			pallet_identity::Call::kill_username { .. } => true,
			pallet_identity::Call::__Ignore(..) => false,
		},

		// Pallets without allowed calls. Calls they get in the future are denied as well.
		RuntimeCall::System(..) => false,
		RuntimeCall::ParachainSystem(..) => false,
		RuntimeCall::Timestamp(..) => false,
		RuntimeCall::ParachainInfo(..) => false,
		RuntimeCall::MultiBlockMigrations(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::Assets(..) => false,
		RuntimeCall::AssetRate(..) => false,
		RuntimeCall::OriginRestriction(..) => false,
		RuntimeCall::AssetConversion(..) => false,
		RuntimeCall::PoolAssets(..) => false,
		RuntimeCall::CollatorSelection(..) => false,
		RuntimeCall::Session(..) => false,
		RuntimeCall::ValidatorCollators(..) => false,
		RuntimeCall::XcmpQueue(..) => false,
		RuntimeCall::PolkadotXcm(..) => false,
		RuntimeCall::CumulusXcm(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::Proxy(..) => false,
		RuntimeCall::People(..) => false,
		RuntimeCall::Game(..) => false,
		RuntimeCall::Score(..) => false,
		RuntimeCall::NftCredits(..) => false,
		RuntimeCall::DummyDim(..) => false,
		RuntimeCall::PeopleLite(..) => false,
		RuntimeCall::Resources(..) => false,
		RuntimeCall::ChunksManager(..) => false,
		RuntimeCall::Members(..) => false,
		RuntimeCall::Coinage(..) => false,
		RuntimeCall::MembersNotifier(..) => false,
		RuntimeCall::Airdrop(..) => false,
		RuntimeCall::Honour(..) => false,
		RuntimeCall::PeopleAirdrops(..) => false,
		RuntimeCall::Parameters(..) => false,
		RuntimeCall::NetworkSuffix(..) => false,
	}
}

/// Filter of [`ProxyType::IdentityJudgement`].
fn identity_judgement(c: &RuntimeCall) -> bool {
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
		RuntimeCall::Multisig(call) => match call {
			pallet_multisig::Call::as_multi_threshold_1 { .. } => true,
			pallet_multisig::Call::as_multi { .. } => true,
			pallet_multisig::Call::approve_as_multi { .. } => true,
			pallet_multisig::Call::cancel_as_multi { .. } => true,
			pallet_multisig::Call::poke_deposit { .. } => true,
			pallet_multisig::Call::__Ignore(..) => false,
		},
		RuntimeCall::Identity(call) => match call {
			pallet_identity::Call::add_registrar { .. } => false,
			pallet_identity::Call::remove_registrar { .. } => false,
			pallet_identity::Call::set_identity { .. } => false,
			pallet_identity::Call::set_subs { .. } => false,
			pallet_identity::Call::clear_identity { .. } => false,
			pallet_identity::Call::request_judgement { .. } => false,
			pallet_identity::Call::cancel_request { .. } => false,
			pallet_identity::Call::set_fee { .. } => false,
			pallet_identity::Call::set_account_id { .. } => false,
			pallet_identity::Call::set_fields { .. } => false,
			pallet_identity::Call::provide_judgement { .. } => true,
			pallet_identity::Call::kill_identity { .. } => false,
			pallet_identity::Call::add_sub { .. } => false,
			pallet_identity::Call::rename_sub { .. } => false,
			pallet_identity::Call::remove_sub { .. } => false,
			pallet_identity::Call::quit_sub { .. } => false,
			pallet_identity::Call::add_username_authority { .. } => false,
			pallet_identity::Call::remove_username_authority { .. } => false,
			pallet_identity::Call::set_username_for { .. } => false,
			pallet_identity::Call::accept_username { .. } => false,
			pallet_identity::Call::remove_expired_approval { .. } => false,
			pallet_identity::Call::set_primary_username { .. } => false,
			pallet_identity::Call::unbind_username { .. } => false,
			pallet_identity::Call::remove_username { .. } => false,
			pallet_identity::Call::kill_username { .. } => false,
			pallet_identity::Call::__Ignore(..) => false,
		},

		// Pallets without allowed calls. Calls they get in the future are denied as well.
		RuntimeCall::System(..) => false,
		RuntimeCall::ParachainSystem(..) => false,
		RuntimeCall::Timestamp(..) => false,
		RuntimeCall::ParachainInfo(..) => false,
		RuntimeCall::MultiBlockMigrations(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::Assets(..) => false,
		RuntimeCall::AssetRate(..) => false,
		RuntimeCall::OriginRestriction(..) => false,
		RuntimeCall::AssetConversion(..) => false,
		RuntimeCall::PoolAssets(..) => false,
		RuntimeCall::CollatorSelection(..) => false,
		RuntimeCall::Session(..) => false,
		RuntimeCall::ValidatorCollators(..) => false,
		RuntimeCall::XcmpQueue(..) => false,
		RuntimeCall::PolkadotXcm(..) => false,
		RuntimeCall::CumulusXcm(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::Proxy(..) => false,
		RuntimeCall::People(..) => false,
		RuntimeCall::Game(..) => false,
		RuntimeCall::Score(..) => false,
		RuntimeCall::NftCredits(..) => false,
		RuntimeCall::DummyDim(..) => false,
		RuntimeCall::PeopleLite(..) => false,
		RuntimeCall::Resources(..) => false,
		RuntimeCall::ChunksManager(..) => false,
		RuntimeCall::Members(..) => false,
		RuntimeCall::Coinage(..) => false,
		RuntimeCall::MembersNotifier(..) => false,
		RuntimeCall::Airdrop(..) => false,
		RuntimeCall::Honour(..) => false,
		RuntimeCall::PeopleAirdrops(..) => false,
		RuntimeCall::Parameters(..) => false,
		RuntimeCall::NetworkSuffix(..) => false,
	}
}

/// Filter of [`ProxyType::Collator`].
fn collator(c: &RuntimeCall) -> bool {
	match c {
		// Pallets with allowed calls: every call is listed.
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

		// Pallets without allowed calls. Calls they get in the future are denied as well.
		RuntimeCall::System(..) => false,
		RuntimeCall::ParachainSystem(..) => false,
		RuntimeCall::Timestamp(..) => false,
		RuntimeCall::ParachainInfo(..) => false,
		RuntimeCall::MultiBlockMigrations(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::Assets(..) => false,
		RuntimeCall::AssetRate(..) => false,
		RuntimeCall::OriginRestriction(..) => false,
		RuntimeCall::AssetConversion(..) => false,
		RuntimeCall::PoolAssets(..) => false,
		RuntimeCall::Session(..) => false,
		RuntimeCall::ValidatorCollators(..) => false,
		RuntimeCall::XcmpQueue(..) => false,
		RuntimeCall::PolkadotXcm(..) => false,
		RuntimeCall::CumulusXcm(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::Proxy(..) => false,
		RuntimeCall::Identity(..) => false,
		RuntimeCall::People(..) => false,
		RuntimeCall::Game(..) => false,
		RuntimeCall::Score(..) => false,
		RuntimeCall::NftCredits(..) => false,
		RuntimeCall::DummyDim(..) => false,
		RuntimeCall::PeopleLite(..) => false,
		RuntimeCall::Resources(..) => false,
		RuntimeCall::ChunksManager(..) => false,
		RuntimeCall::Members(..) => false,
		RuntimeCall::Coinage(..) => false,
		RuntimeCall::MembersNotifier(..) => false,
		RuntimeCall::Airdrop(..) => false,
		RuntimeCall::Honour(..) => false,
		RuntimeCall::PeopleAirdrops(..) => false,
		RuntimeCall::Parameters(..) => false,
		RuntimeCall::NetworkSuffix(..) => false,
	}
}

/// Filter of [`ProxyType::Staking`].
fn staking(c: &RuntimeCall) -> bool {
	match c {
		// Pallets with allowed calls: every call is listed.
		RuntimeCall::Session(call) => match call {
			pallet_session::Call::set_keys { .. } => true,
			pallet_session::Call::purge_keys { .. } => true,
			pallet_session::Call::__Ignore(..) => false,
		},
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

		// Pallets without allowed calls. Calls they get in the future are denied as well.
		RuntimeCall::System(..) => false,
		RuntimeCall::ParachainSystem(..) => false,
		RuntimeCall::Timestamp(..) => false,
		RuntimeCall::ParachainInfo(..) => false,
		RuntimeCall::MultiBlockMigrations(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::Assets(..) => false,
		RuntimeCall::AssetRate(..) => false,
		RuntimeCall::OriginRestriction(..) => false,
		RuntimeCall::AssetConversion(..) => false,
		RuntimeCall::PoolAssets(..) => false,
		RuntimeCall::CollatorSelection(..) => false,
		RuntimeCall::ValidatorCollators(..) => false,
		RuntimeCall::XcmpQueue(..) => false,
		RuntimeCall::PolkadotXcm(..) => false,
		RuntimeCall::CumulusXcm(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::Multisig(..) => false,
		RuntimeCall::Identity(..) => false,
		RuntimeCall::People(..) => false,
		RuntimeCall::Game(..) => false,
		RuntimeCall::Score(..) => false,
		RuntimeCall::NftCredits(..) => false,
		RuntimeCall::DummyDim(..) => false,
		RuntimeCall::PeopleLite(..) => false,
		RuntimeCall::Resources(..) => false,
		RuntimeCall::ChunksManager(..) => false,
		RuntimeCall::Members(..) => false,
		RuntimeCall::Coinage(..) => false,
		RuntimeCall::MembersNotifier(..) => false,
		RuntimeCall::Airdrop(..) => false,
		RuntimeCall::Honour(..) => false,
		RuntimeCall::PeopleAirdrops(..) => false,
		RuntimeCall::Parameters(..) => false,
		RuntimeCall::NetworkSuffix(..) => false,
	}
}

/// Filter of [`ProxyType::StakingOperator`].
fn staking_operator(c: &RuntimeCall) -> bool {
	match c {
		// Pallets with allowed calls: every call is listed.
		RuntimeCall::Session(call) => match call {
			pallet_session::Call::set_keys { .. } => true,
			pallet_session::Call::purge_keys { .. } => true,
			pallet_session::Call::__Ignore(..) => false,
		},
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

		// Pallets without allowed calls. Calls they get in the future are denied as well.
		RuntimeCall::System(..) => false,
		RuntimeCall::ParachainSystem(..) => false,
		RuntimeCall::Timestamp(..) => false,
		RuntimeCall::ParachainInfo(..) => false,
		RuntimeCall::MultiBlockMigrations(..) => false,
		RuntimeCall::Balances(..) => false,
		RuntimeCall::Assets(..) => false,
		RuntimeCall::AssetRate(..) => false,
		RuntimeCall::OriginRestriction(..) => false,
		RuntimeCall::AssetConversion(..) => false,
		RuntimeCall::PoolAssets(..) => false,
		RuntimeCall::CollatorSelection(..) => false,
		RuntimeCall::ValidatorCollators(..) => false,
		RuntimeCall::XcmpQueue(..) => false,
		RuntimeCall::PolkadotXcm(..) => false,
		RuntimeCall::CumulusXcm(..) => false,
		RuntimeCall::MessageQueue(..) => false,
		RuntimeCall::Multisig(..) => false,
		RuntimeCall::Proxy(..) => false,
		RuntimeCall::Identity(..) => false,
		RuntimeCall::People(..) => false,
		RuntimeCall::Game(..) => false,
		RuntimeCall::Score(..) => false,
		RuntimeCall::NftCredits(..) => false,
		RuntimeCall::DummyDim(..) => false,
		RuntimeCall::PeopleLite(..) => false,
		RuntimeCall::Resources(..) => false,
		RuntimeCall::ChunksManager(..) => false,
		RuntimeCall::Members(..) => false,
		RuntimeCall::Coinage(..) => false,
		RuntimeCall::MembersNotifier(..) => false,
		RuntimeCall::Airdrop(..) => false,
		RuntimeCall::Honour(..) => false,
		RuntimeCall::PeopleAirdrops(..) => false,
		RuntimeCall::Parameters(..) => false,
		RuntimeCall::NetworkSuffix(..) => false,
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
