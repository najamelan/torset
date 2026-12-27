# TODO

- _chrono_ is unmaintained (RUSTSEC-2026-0543), decide what to replace it with. It's in the public API:
  `MicroDescriptor::publication`. `cargo deny` fails until then.
- Support ipv6: the `a` lines of the consensus.
- nftables: without `--ports`, an ip address appears once for every relay that runs on it. nft accepts that, but
  removing the duplicates would make the file smaller.
- Refuse ipset names longer than 27 characters instead of letting `ipset restore` fail.
- The fuzzer in the submodule torset-alf depends on `../torset`, which only exists if it's checked out next to torset
  instead of inside it.
