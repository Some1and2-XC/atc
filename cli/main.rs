use mlua::Lua;

fn main() -> Result<(), Box<dyn std::error::Error>> {

    // let lua = Lua::new();
    let lua = Lua::new();
    lua.load_std_libs(mlua::StdLib::OS)?;
    lua.load_std_libs(mlua::StdLib::IO)?;
    let globals = lua.globals();

    /*
    // Foobar example
    let script = r#"
        function foobar(n)
            local out = {}
            for i = 1, n do
                local by5 = (i % 5) == 0
                local by7 = (i % 7) == 0
                if by5 and by7 then
                    out[#out + 1] = "foobar"
                elseif by5 then
                    out[#out + 1] = "foo"
                elseif by7 then
                    out[#out + 1] = "bar"
                else
                    out[#out + 1] = tostring(i)
                end
            end
            return out
        end
    "#;
    let _ = lua.load(script).exec()?;
    let foobar: mlua::Function = globals.get("foobar").unwrap();
    let _ = foobar.call(30)
        .map(|v: mlua::Table|
            v.sequence_values::<String>()
                .filter_map(|v| v.ok())
                .collect::<Vec<_>>()
        )
        .unwrap()
        .iter().enumerate().map(|(i,  s)|
            println!("{:3}: {}", i + 1 , s)
        )
        .collect::<Vec<_>>()
        ;

    let fetch = lua.create_function(|_, url: String| {
        let body = reqwest::blocking::get(&url)
            .map_err(|e| mlua::Error::external(e))?
            .text()
            .map_err(|e| mlua::Error::external(e))?
            ;
        return Ok(body);
    })?;
    globals.set("fetch", fetch)?;

    lua.load(r#"
        local body = fetch("https://www.rust-lang.org/")
        print(body)
    "#).exec()?;
    let fetch: mlua::Function = globals.get("fetch")?;
    let res: mlua::String = fetch.call("http://example.com")?;
    println!("Result: `{}`", res.to_string_lossy());
    */

    lua.load(r#"

        print("Current directory:")
        local handle = io.popen("pwd")  -- works on Unix
        local result = handle:read("*a")
        handle:close()
        print(result)

        print("Listing /tmp:")
        local res = os.execute("ls /tmp")
        print("os.execute returned:", res)

    "#).exec()?;

    return Ok(());

}
