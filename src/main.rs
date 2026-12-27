#![ allow( clippy::suspicious_else_formatting ) ]

mod import
{
	pub(crate) use
	{
		anyhow    :: { Context                                             } ,
		clap      :: { Arg, ArgAction, Command                             } ,
		libtorset :: { ipset, nft_var, parse_descriptors, read_descriptors } ,
		std       :: { fs, process                                         } ,
	};
}


use import::*;


/// Our type alias for handling errors throughout torset.
//
type TorsetResult<T> = anyhow::Result<T>;


const DEFAULT_SETNAME: &str = "tornodes";
const DEFAULT_INPUT  : &str = "/var/lib/tor/cached-microdesc-consensus";
const ABOUT          : &str = "Generate or update an ipset or an nftables set of tornodes from the cached microdescriptor file.";


const USAGE: &str = "torset help     [subcommand]
             torset ipset    [set_name]   [OPTIONS] | ipset restore
             torset nftables [var_name]   [OPTIONS] > /etc/tornodes.conf";


const INPUT_HELP: &str =

	"Where to read the consensus file from. Note that the default value usually requires torset to be run as root. \
If you don't want torset to run as root, you can pipe to stdin. Special value accepted: 'stdin'.";


const HELP_TEMPLATE: &str =
"
{name}     : {about}
version    : {version} (by {author})

usage      : {usage}

description: {name} creates an ipset or an nftables variable containing all tor nodes, for use in firewalls.
             If you want to transparently reroute traffic through tor, you would create a firewall rule to make
             sure no other outgoing connections get through, and you would not want to reroute traffic that already
             connects to tor, to avoid double torifying.

             With the help of the set generated from torset you can do this in the most common firewalls on linux. Firehol does
             not support ipsets with ports, so if you don't want to bother modifying the iptables rules, you can still generate
             an ipset without the --ports option to get ip addresses only.

             {name} does not generate ip6 sets.

{subcommands}

{options}
";


fn main()
{
	env_logger::init();

	if let Err(err) = try_main()
	{
		// Print the error, including all of its underlying causes.
		//
		eprintln!( "{}", pretty_error(&err) );

		process::exit(1);
	}
}



fn try_main() -> TorsetResult<()>
{
	let matches = command().get_matches();

	// The global options can be given before or after the subcommand, clap makes them available in both.
	//
	let (format, args) = matches.subcommand().expect( "clap to require a subcommand" );
	let ports          = args.get_flag( "ports" );
	let value          = |id: &str| args.get_one::<String>(id).expect( "argument to have a default value" ).as_str();
	let data           = read_descriptors( Some(value("input")) )?;
	let parsed         = parse_descriptors( &data )?;

	let out = match format
	{
		"ipset"    => ipset  ( &parsed, value("set_name"), ports )       ,
		"nftables" => nft_var( &parsed, value("var_name"), ports )       ,
		_          => unreachable!( "clap refuses unknown subcommands" ) ,
	};


	match value( "output" )
	{
		"stdout" => print!( "{out}" )                                            ,
		"stderr" => eprint!( "{out}" )                                           ,
		file     => fs::write( file, &out ).with_context( || file.to_string() )? ,
	}


	Ok(())
}



/// Return a prettily formatted error, including its entire causal chain.
//
fn pretty_error( err: &anyhow::Error ) -> String
{
	let mut pretty = err.to_string();


	for cause in err.chain()
	{
		pretty.push_str(  ": "              );
		pretty.push_str( &cause.to_string() );
	}


	pretty
}



fn command() -> Command
{
	Command::new( "torset" )

		.author                ( env!("CARGO_PKG_AUTHORS") )
		.version               ( env!("CARGO_PKG_VERSION") )
		.about                 ( ABOUT                     )
		.override_usage        ( USAGE                     )
		.help_template         ( HELP_TEMPLATE             )
		.max_term_width        ( 120                       )
		.propagate_version     ( true                      )
		.subcommand_required   ( true                      )
		.arg_required_else_help( true                      )
		.subcommand            ( ipset_command()           )
		.subcommand            ( nftables_command()        )
		.arg                   ( input_arg()               )
		.arg                   ( output_arg()              )
		.arg                   ( ports_arg()               )
}



fn ipset_command() -> Command
{
	let set_name = Arg::new( "set_name" )

		.help( "The name of the ipset to create or replace" )
		.default_value( DEFAULT_SETNAME );


	Command::new( "ipset" )

		.about         ( "Generate an ipset of tor nodes"                    )
		.override_usage( "torset ipset [set_name] [OPTIONS] | ipset restore" )
		.arg           ( set_name                                            )
}


fn nftables_command() -> Command
{
	let var_name = Arg::new( "var_name" )

		.help( "The name of the nftables variable containing the set" )
		.default_value( DEFAULT_SETNAME );


	Command::new( "nftables" )

		.about         ( "Generate an nftables set of tor nodes"                              )
		.override_usage( "torset nftables [var_name] [OPTIONS] > /etc/nftables/tornodes.conf" )
		.arg           ( var_name                                                             )
}


fn input_arg() -> Arg
{
	Arg::new( "input" )

		.help         ( INPUT_HELP    )
		.long         ( "input"       )
		.short        ( 'i'           )
		.value_name   ( "filename"    )
		.default_value( DEFAULT_INPUT )
		.global       ( true          )
}


fn output_arg() -> Arg
{
	Arg::new( "output" )

		.help         ( "Where to send the results. Special values accepted: 'stdout' and 'stderr'" )
		.long         ( "output"   )
		.short        ( 'o'        )
		.value_name   ( "filename" )
		.default_value( "stdout"   )
		.global       ( true       )
}


fn ports_arg() -> Arg
{
	Arg::new( "ports" )

		.help  ( "Whether to make a set with both ip addresses and ports" )
		.long  ( "ports"                                                  )
		.short ( 'p'                                                      )
		.action( ArgAction::SetTrue                                       )
		.global( true                                                     )
}


#[ cfg( test ) ]
//
mod tests
{
	use super::*;


	// Clap checks the definition of the arguments at runtime, in debug builds only.
	//
	#[ test ]
	//
	fn clap_definition()
	{
		command().debug_assert();
	}
}
