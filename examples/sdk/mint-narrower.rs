use fjell_sdk::abi::SysError;
use fjell_sdk::cap::{CapHandle, CapRights};
use fjell_sdk::syscall::sys_cap_mint;

const SLOT_CHILD: u32 = 7; // an empty slot of your own CSpace

pub fn narrow() -> Result<(), SysError> {
    // Mint into `SLOT_CHILD` a copy of the capability in slot 1 that can only SEND.
    let parent = CapHandle(1);
    let _child = sys_cap_mint(parent, SLOT_CHILD, CapRights::SEND.0)?;
    Ok(())
}
