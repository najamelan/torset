// Run the binary like a user would.
//
// Tested:
//
// - ✔ ipset and nftables output on stdout, with default and custom names
// - ✔ global options before and after the subcommand
// - ✔ read from stdin
// - ✔ write to a file and to stderr
// - ✔ no subcommand shows the help and fails
// - ✔ an error is shown once, with its cause
// - ✔ a closed stdout is an error, not a panic
//
use std::{ fs, io::Write, process::{ Command, Output, Stdio } };


const NODE: &str = "r CalyxInstitute14 ABG9JIWtRdmE7EFZyI/AZuXjMA4 2018-01-13 08:19:04 162.247.72.201 443 80\n";


fn torset( args: &[&str], stdin: &str ) -> Output
{
	let mut child = Command::new( env!("CARGO_BIN_EXE_torset") )

		.args  ( args           )
		.stdin ( Stdio::piped() )
		.stdout( Stdio::piped() )
		.stderr( Stdio::piped() )
		.spawn ()
		.expect( "spawn torset" );


	// Torset might exit without reading its input.
	//
	let _ = child.stdin.take().expect( "stdin" ).write_all( stdin.as_bytes() );

	child.wait_with_output().expect( "wait for torset" )
}



fn stdout( args: &[&str], stdin: &str ) -> String
{
	let out = torset( args, stdin );

	assert!( out.status.success(), "{}", String::from_utf8_lossy(&out.stderr) );

	String::from_utf8( out.stdout ).expect( "valid utf8" )
}


#[ test ]
//
fn ipset()
{
	let out = stdout( &["ipset", "-i", "stdin"], NODE );

	assert!( out.starts_with("create tornodes hash:ip -exist\n")      );
	assert!( out.contains("add tmp_tornodes 162.247.72.201 -exist\n") );
}


#[ test ]
//
fn nftables()
{
	assert_eq!( stdout(&["nftables", "-i", "stdin"], NODE), "define tornodes = {162.247.72.201,};\n" );
}


#[ test ]
//
fn custom_name()
{
	let ipset = stdout( &[ "ipset"   , "custom", "-i", "stdin" ], NODE );
	let nft   = stdout( &[ "nftables", "custom", "-i", "stdin" ], NODE );

	assert!( ipset.contains("swap tmp_custom custom\n") );
	assert!( nft.starts_with("define custom = {")       );
}


#[ test ]
//
fn options_before_and_after_subcommand()
{
	let before = stdout( &[ "--ports" , "--input", "stdin", "nftables" ], NODE );
	let after  = stdout( &[ "nftables", "--input", "stdin", "--ports"  ], NODE );

	assert_eq!( before, "define tornodes = {162.247.72.201 . 443,162.247.72.201 . 80,};\n" );
	assert_eq!( before, after                                                              );
}


#[ test ]
//
fn output_to_file()
{
	let path = std::env::temp_dir().join( format!("torset-test-{}", std::process::id()) );
	let file = path.to_str().expect( "utf8 path" );
	let out  = stdout( &["nftables", "-i", "stdin", "-o", file], NODE );
	let read = fs::read_to_string( &path );

	fs::remove_file( &path ).expect( "remove test file" );

	assert_eq!( out, "" );
	assert_eq!( read.expect("read output file"), "define tornodes = {162.247.72.201,};\n" );
}


#[ test ]
//
fn output_to_stderr()
{
	let out = torset( &["nftables", "-i", "stdin", "-o", "stderr"], NODE );

	assert!( out.status.success()  );
	assert!( out.stdout.is_empty() );

	assert_eq!( String::from_utf8_lossy(&out.stderr), "define tornodes = {162.247.72.201,};\n" );
}


#[ test ]
//
fn no_subcommand()
{
	let out = torset( &[], "" );

	assert!( !out.status.success()                                                      );
	assert!(  String::from_utf8_lossy(&out.stderr).contains("usage      : torset help") );
}


#[ test ]
//
fn error_shown_once()
{
	let out = torset( &["ipset", "-i", "/nonexistent"], "" );
	let err = String::from_utf8_lossy( &out.stderr );

	assert_eq!( out.status.code(), Some(1) );
	assert_eq!( err.matches("/nonexistent").count(), 1, "{err}" );
	assert!( err.contains("No such file or directory"), "{err}" );
}



#[ test ]
//
fn closed_stdout()
{
	let mut child = Command::new( env!("CARGO_BIN_EXE_torset") )

		.args  ( ["ipset", "-i", "stdin"] )
		.stdin ( Stdio::piped()           )
		.stdout( Stdio::piped()           )
		.stderr( Stdio::piped()           )
		.spawn ()
		.expect( "spawn torset" );


	// Torset only writes once it has read all of stdin, so stdout is always closed by then.
	//
	drop( child.stdout.take() );
	child.stdin.take().expect( "stdin" ).write_all( NODE.as_bytes() ).expect( "write stdin" );

	let out = child.wait_with_output().expect( "wait for torset" );
	let err = String::from_utf8_lossy( &out.stderr );

	assert_eq!( out.status.code(), Some(1), "{err}" );

	assert!( err.contains("Writing to stdout"), "{err}" );
}
