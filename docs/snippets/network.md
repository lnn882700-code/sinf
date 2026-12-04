# Reading network information

```rust,ignore
use sinf::network::Networks;

let networks = Networks::new_with_refreshed_list()?;
for (name, data) in &networks {
    println!(
        "{}: down {} B / up {} B",
        name.display(),
        data.total_received(),
        data.total_transmitted(),
    );
    println!("mac: {:?}", data.mac_address());
    for ip in data.ip_networks() {
        println!("ip: {ip}");
    }
}
```

`received()` and `transmitted()` return the delta since the previous refresh;
`total_received()` and `total_transmitted()` return accumulated counters.
