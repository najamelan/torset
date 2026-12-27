# TODO

- Support ipv6: the `a` lines of the consensus.
- nftables: without `--ports`, an ip address appears once for every relay that runs on it. nft accepts that, but
  removing the duplicates would make the file smaller.
- Refuse ipset names longer than 27 characters instead of letting `ipset restore` fail.
