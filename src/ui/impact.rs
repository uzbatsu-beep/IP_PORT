//! Planned scan impact. No network activity or scanner behavior changes.
use crate::app::ScopePreview;
use crate::scanner::ScanProtocol;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpactLevel {
    Low,
    Medium,
    High,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HighReason {
    Concurrency,
    Snmp,
    WideIpv4,
    ProbeCount,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImpactInput {
    pub scope: ScopePreview,
    pub protocol: ScanProtocol,
    pub concurrency: usize,
    pub banner_grabbing: bool,
    pub snmp_probe: bool,
    pub wide_ipv4: bool,
    pub timeout_ms: u64,
    pub banner_timeout_ms: u64,
}

impl ImpactInput {
    pub fn high_reasons(self) -> impl Iterator<Item = HighReason> {
        [
            (self.concurrency > 256, HighReason::Concurrency),
            (
                self.protocol == ScanProtocol::Udp && self.snmp_probe,
                HighReason::Snmp,
            ),
            (self.wide_ipv4, HighReason::WideIpv4),
            (self.scope.probes > 10_000, HighReason::ProbeCount),
        ]
        .into_iter()
        .filter_map(|(applies, reason)| applies.then_some(reason))
    }

    pub fn level(self) -> ImpactLevel {
        if self.high_reasons().next().is_some() {
            ImpactLevel::High
        } else if self.protocol == ScanProtocol::Tcp
            && self.concurrency <= 32
            && !self.banner_grabbing
            && self.scope.targets <= 256
        {
            ImpactLevel::Low
        } else {
            ImpactLevel::Medium
        }
    }

    pub fn estimate_ms(self) -> u128 {
        // Mirror the existing scheduler bounds. TCP banner reads can include
        // an additional HTTP title read (up to 150 ms).
        let waves = self.scope.probes.div_ceil(self.concurrency.clamp(1, 1024));
        let banner_ms = if self.protocol == ScanProtocol::Tcp && self.banner_grabbing {
            u128::from(self.banner_timeout_ms)
                + u128::from(self.banner_timeout_ms.saturating_sub(250).min(150))
        } else {
            0
        };
        waves as u128 * (u128::from(self.timeout_ms) + banner_ms)
    }
}

/// Metadata from the original, already validated target input, not the
/// expanded or excluded address count. Match the parser's comment convention.
pub fn contains_ipv4_16(input: &str) -> bool {
    input
        .lines()
        .map(str::trim)
        .any(|line| matches!(line.parse::<ipnet::Ipv4Net>(), Ok(net) if net.prefix_len() == 16))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> ImpactInput {
        ImpactInput {
            scope: ScopePreview {
                targets: 256,
                hostnames: 0,
                excluded: 0,
                ports: 1,
                probes: 256,
            },
            protocol: ScanProtocol::Tcp,
            concurrency: 32,
            banner_grabbing: false,
            snmp_probe: false,
            wide_ipv4: false,
            timeout_ms: 800,
            banner_timeout_ms: 1000,
        }
    }

    #[test]
    fn boundaries_and_high_priority() {
        let mut plan = input();
        for (concurrency, expected) in [
            (31, ImpactLevel::Low),
            (32, ImpactLevel::Low),
            (33, ImpactLevel::Medium),
            (255, ImpactLevel::Medium),
            (256, ImpactLevel::Medium),
            (257, ImpactLevel::High),
        ] {
            plan.concurrency = concurrency;
            assert_eq!(plan.level(), expected);
        }
        plan = input();
        for (targets, expected) in [
            (255, ImpactLevel::Low),
            (256, ImpactLevel::Low),
            (257, ImpactLevel::Medium),
        ] {
            plan.scope.targets = targets;
            plan.scope.probes = targets;
            assert_eq!(plan.level(), expected);
        }
        plan = input();
        for (probes, expected) in [
            (9_999, ImpactLevel::Low),
            (10_000, ImpactLevel::Low),
            (10_001, ImpactLevel::High),
        ] {
            plan.scope.probes = probes;
            assert_eq!(plan.level(), expected);
        }
        plan.wide_ipv4 = true;
        plan.concurrency = 257;
        plan.protocol = ScanProtocol::Udp;
        plan.snmp_probe = true;
        assert_eq!(
            plan.high_reasons().collect::<Vec<_>>(),
            [
                HighReason::Concurrency,
                HighReason::Snmp,
                HighReason::WideIpv4,
                HighReason::ProbeCount,
            ]
        );
    }

    #[test]
    fn protocol_banners_and_original_cidr() {
        let mut plan = input();
        plan.banner_grabbing = true;
        assert_eq!(plan.level(), ImpactLevel::Medium);
        plan.banner_grabbing = false;
        plan.snmp_probe = true;
        assert_eq!(plan.level(), ImpactLevel::Low);
        plan.protocol = ScanProtocol::Udp;
        assert_eq!(plan.level(), ImpactLevel::High);
        plan.snmp_probe = false;
        assert_eq!(plan.level(), ImpactLevel::Medium);
        plan = input();
        plan.wide_ipv4 = true;
        assert_eq!(plan.level(), ImpactLevel::High);
        assert!(contains_ipv4_16(" 192.0.0.0/16\n127.0.0.1"));
        assert!(!contains_ipv4_16("# 192.0.0.0/16\n192.0.0.0/17"));
        assert!(!contains_ipv4_16("2001:db8::/120\n192.0.0.1-192.0.255.254"));
    }

    #[test]
    fn estimate_uses_waves_and_tcp_banner_waits_only() {
        let mut plan = input();
        plan.scope.probes = 33;
        assert_eq!(plan.estimate_ms(), 1600);
        plan.banner_grabbing = true;
        assert_eq!(plan.estimate_ms(), 3900);
        plan.banner_timeout_ms = 300;
        assert_eq!(plan.estimate_ms(), 2300);
        plan.protocol = ScanProtocol::Udp;
        assert_eq!(plan.estimate_ms(), 1600);
        plan.concurrency = 0;
        assert_eq!(plan.estimate_ms(), 26_400);
    }
}
