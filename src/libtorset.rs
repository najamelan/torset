//! Parse the microdescriptor consensus of tor and generate firewall sets with the addresses of all relays.
#![ allow( clippy::suspicious_else_formatting ) ]

mod ipset           ;
mod microdescriptor ;
mod nftables        ;

pub use ipset           :: ipset                  ;
pub use microdescriptor :: *                      ;
pub use nftables        :: { nft_plain, nft_var } ;


mod import
{
	pub(crate) use
	{
		anyhow :: { ensure, Context                        } ,
		jiff   :: { civil::DateTime, tz::Offset, Timestamp } ,
		log    :: { error                                  } ,
		std    :: { fs, io, net::Ipv4Addr                  } ,
	};
}


use import::*;


const DEFAULT_INPUT_FILE: &str = "/var/lib/tor/cached-microdesc-consensus";


/// Parse all relays (the `r` lines) in the text of a microdescriptor consensus. Lines that can't be parsed are skipped,
/// and their number is logged as an error.
///
/// Returns an error if there isn't a single valid one.
//
pub fn parse_descriptors( input: &str ) -> Result< Vec<MicroDescriptor>, anyhow::Error >
{
	// There were 6125 relays in the consensus at the beginning of 2018, and 9973 at the end of 2026.
	//
	let mut out    : Vec<MicroDescriptor> = Vec::with_capacity( 10_000 );
	let mut counter: usize = 0;


	for line in input.lines().filter( |l| l.starts_with( "r " ) )
	{
		match MicroDescriptor::new( line )
		{
			Ok ( parsed ) => out.push( parsed ) ,
			Err( _      ) => counter += 1       ,
		}
	}


	ensure!( !out.is_empty(), "Could not find any valid microdescriptor in the text passed in." );

	// Get some feedback about whether we get in a lot of lines that fail to parse.
	//
	if counter != 0 { error!( "Number of microdescriptor lines that failed to parse: {counter}" ); }

	Ok(out)
}



/// Read a consensus file into a string. The special value `stdin` reads from standard input. Without a file, it reads the
/// default one of tor: `/var/lib/tor/cached-microdesc-consensus`.
//
pub fn read_descriptors( file: Option<&str> ) -> Result<String, anyhow::Error>
{
	let path = file.unwrap_or( DEFAULT_INPUT_FILE );

	if path == "stdin"
	{
		io::read_to_string( io::stdin() ).context( "Reading from stdin" )
	}

	else
	{
		fs::read_to_string( path ).with_context( || path.to_string() )
	}
}



#[ cfg( test ) ]
//
mod tests
{
	use super::*;



	#[ test ]
	//
	fn read_descriptor_find2()
	{
		let input = "pr Cons=1-2 Desc=1-2 DirCache=1-2 HSDir=1-2 HSIntro=3-4 HSRend=1-2 Link=1-4 LinkAuth=1,3 Microdesc=1-2 Relay=1-2
w Bandwidth=344
r dominicTORetto U/ZsC3HFraxCy7dN4mw2YDEldso 2018-01-13 17:06:14 159.203.15.100 80 0
m UtOUktMsVBDmr0Y/rczRG8Ymek1XWZDRVClsiA8GY78
s Fast Guard Running Stable V2Dir Valid
v Tor 0.3.1.9
pr Cons=1-2 Desc=1-2 DirCache=1-2 HSDir=1-2 HSIntro=3-4 HSRend=1-2 Link=1-4 LinkAuth=1,3 Microdesc=1-2 Relay=1-2
w Bandwidth=10800
r UbuntuCore201 U/oDBUt/V5j9RE6nLLFw8ngffKw 2018-01-13 15:30:49 88.175.188.246 33841 0
m 2yd/vfmaGts8m3AWoKM5BNbvPTUVMiHzrVpq+jbfaOs
s Running V2Dir Valid
v Tor 0.3.1.9";
		let result = parse_descriptors( input );

		assert!( result.is_ok() );
		assert_eq!( result.unwrap().len(), 2 );
	}



	#[ test ]
	//
	fn read_from_file()
	{
		let input  = read_descriptors( Some("data/sample_consensus") ).expect( "Can not open file data/sample_consensus" );
		let result = parse_descriptors( &input );

		assert!( result.is_ok() );
		assert_eq!( result.unwrap().len(), 6124 );
	}
}
