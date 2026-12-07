#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster CPU%s, containing CORE_?_ENTRY_ADDR%s, Core_?_ENTRY_CHECK, Core_?_MESSAGE_ADDR, Core_?_MESSAGE_MAX, Core_?_MESSAGE_PHASE, Core_?_NMI_MASK, Core_?_NMI_MASK_CANCLE, Core_?_NMI_MASK_DISABLE, Core_?_NMI_MASK_ENABLE, Core_?_NMI_MASK_PHASE, Core_?_NMI_MASK_TRIGGER_ADDR, CORE_?_STATUSTABLE%s, CORE_?_STATUSTABLE_CURRENT, Core_?_World_Cancel, Core_?_World_DRam0_PIF, Core_?_World_IRam0, Core_?_World_Phase, Core_?_World_PREPARE, Core_?_World_TRIGGER_ADDR, Core_?_World_UPDATE"]
pub struct CPU {
    ptr: *mut u8,
}
unsafe impl Send for CPU {}
unsafe impl crate::FromPtr for CPU {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl CPU {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00..0x34 - Core_0 Entry %s address configuration Register"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `ENTRY_ADDR1` register.</div>"]
    #[inline(always)]
    pub const fn entry_addr(self, n: usize) -> ENTRY_ADDR {
        #[allow(clippy::no_effect)]
        [(); 13][n];
        unsafe { <ENTRY_ADDR>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x34 - Core_0 Entry %s address configuration Register"]
    #[inline(always)]
    pub fn entry_addr_iter(self) -> crate::ArrayIter<ENTRY_ADDR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 13) }
    }
    #[doc = "0x7c - Core_0 Entry check configuration Register"]
    #[inline(always)]
    pub const fn entry_check(self) -> ENTRY_CHECK {
        unsafe { <ENTRY_CHECK>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80..0xb4 - Status register of world switch of entry %s"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `STATUSTABLE1` register.</div>"]
    #[inline(always)]
    pub const fn statustable(self, n: usize) -> STATUSTABLE {
        #[allow(clippy::no_effect)]
        [(); 13][n];
        unsafe { <STATUSTABLE>::from_ptr(self.ptr.wrapping_add(128 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x80..0xb4 - Status register of world switch of entry %s"]
    #[inline(always)]
    pub fn statustable_iter(self) -> crate::ArrayIter<STATUSTABLE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(128), 4, 13) }
    }
    #[doc = "0xfc - Status register of statustable current"]
    #[inline(always)]
    pub const fn statustable_current(self) -> STATUSTABLE_CURRENT {
        unsafe { <STATUSTABLE_CURRENT>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - Clear writer_buffer write address configuration register"]
    #[inline(always)]
    pub const fn message_addr(self) -> MESSAGE_ADDR {
        unsafe { <MESSAGE_ADDR>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - Clear writer_buffer write number configuration register"]
    #[inline(always)]
    pub const fn message_max(self) -> MESSAGE_MAX {
        unsafe { <MESSAGE_MAX>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - Clear writer_buffer status register"]
    #[inline(always)]
    pub const fn message_phase(self) -> MESSAGE_PHASE {
        unsafe { <MESSAGE_PHASE>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x140 - Core_0 trigger address configuration Register"]
    #[inline(always)]
    pub const fn world_trigger_addr(self) -> WORLD_TRIGGER_ADDR {
        unsafe { <WORLD_TRIGGER_ADDR>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - Core_0 prepare world configuration Register"]
    #[inline(always)]
    pub const fn world_prepare(self) -> WORLD_PREPARE {
        unsafe { <WORLD_PREPARE>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - Core_0 configuration update register"]
    #[inline(always)]
    pub const fn world_update(self) -> WORLD_UPDATE {
        unsafe { <WORLD_UPDATE>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - Core_0 configuration cancel register"]
    #[inline(always)]
    pub const fn world_cancel(self) -> WORLD_CANCEL {
        unsafe { <WORLD_CANCEL>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - Core_0 Iram0 world register"]
    #[inline(always)]
    pub const fn world_iram0(self) -> WORLD_IRAM0 {
        unsafe { <WORLD_IRAM0>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - Core_0 dram0 and PIF world register"]
    #[inline(always)]
    pub const fn world_dram0_pif(self) -> WORLD_DRAM0_PIF {
        unsafe { <WORLD_DRAM0_PIF>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - Core_0 world status register"]
    #[inline(always)]
    pub const fn world_phase(self) -> WORLD_PHASE {
        unsafe { <WORLD_PHASE>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x180 - Core_0 NMI mask enable register"]
    #[inline(always)]
    pub const fn nmi_mask_enable(self) -> NMI_MASK_ENABLE {
        unsafe { <NMI_MASK_ENABLE>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - Core_0 NMI mask trigger address register"]
    #[inline(always)]
    pub const fn nmi_mask_trigger_addr(self) -> NMI_MASK_TRIGGER_ADDR {
        unsafe { <NMI_MASK_TRIGGER_ADDR>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - Core_0 NMI mask disable register"]
    #[inline(always)]
    pub const fn nmi_mask_disable(self) -> NMI_MASK_DISABLE {
        unsafe { <NMI_MASK_DISABLE>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - Core_0 NMI mask disable register"]
    #[inline(always)]
    pub const fn nmi_mask_cancel(self) -> NMI_MASK_CANCEL {
        unsafe { <NMI_MASK_CANCEL>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x190 - Core_0 NMI mask register"]
    #[inline(always)]
    pub const fn nmi_mask(self) -> NMI_MASK {
        unsafe { <NMI_MASK>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x194 - Core_0 NMI mask phase register"]
    #[inline(always)]
    pub const fn nmi_mask_phase(self) -> NMI_MASK_PHASE {
        unsafe { <NMI_MASK_PHASE>::from_ptr(self.ptr.wrapping_add(404).cast()) }
    }
}
#[doc = "Core_0 Entry %s address configuration Register\n\nRead-write, reset value `0`. Fields: [`R`](entry_addr::R), [`W`](entry_addr::W)."]
pub type ENTRY_ADDR = crate::Reg<entry_addr::ENTRY_ADDR_SPEC>;
#[doc = "Core_0 Entry %s address configuration Register"]
pub mod entry_addr;
#[doc = "Core_0 Entry check configuration Register\n\nRead-write, reset value `0x02`. Fields: [`R`](entry_check::R), [`W`](entry_check::W)."]
pub type ENTRY_CHECK = crate::Reg<entry_check::ENTRY_CHECK_SPEC>;
#[doc = "Core_0 Entry check configuration Register"]
pub mod entry_check;
#[doc = "Clear writer_buffer write address configuration register\n\nRead-write, reset value `0`. Fields: [`R`](message_addr::R), [`W`](message_addr::W)."]
pub type MESSAGE_ADDR = crate::Reg<message_addr::MESSAGE_ADDR_SPEC>;
#[doc = "Clear writer_buffer write address configuration register"]
pub mod message_addr;
#[doc = "Clear writer_buffer write number configuration register\n\nRead-write, reset value `0`. Fields: [`R`](message_max::R), [`W`](message_max::W)."]
pub type MESSAGE_MAX = crate::Reg<message_max::MESSAGE_MAX_SPEC>;
#[doc = "Clear writer_buffer write number configuration register"]
pub mod message_max;
#[doc = "Clear writer_buffer status register\n\nRead-only, reset value `0`. Fields: [`R`](message_phase::R)."]
pub type MESSAGE_PHASE = crate::Reg<message_phase::MESSAGE_PHASE_SPEC>;
#[doc = "Clear writer_buffer status register"]
pub mod message_phase;
#[doc = "Core_0 NMI mask register\n\nRead-write, reset value `0`. Fields: [`R`](nmi_mask::R), [`W`](nmi_mask::W)."]
pub type NMI_MASK = crate::Reg<nmi_mask::NMI_MASK_SPEC>;
#[doc = "Core_0 NMI mask register"]
pub mod nmi_mask;
#[doc = "Core_0 NMI mask disable register\n\nWrite-only, reset value `0`. Fields: [`W`](nmi_mask_cancel::W)."]
pub type NMI_MASK_CANCEL = crate::Reg<nmi_mask_cancel::NMI_MASK_CANCEL_SPEC>;
#[doc = "Core_0 NMI mask disable register"]
pub mod nmi_mask_cancel;
#[doc = "Core_0 NMI mask disable register\n\nWrite-only, reset value `0`. Fields: [`W`](nmi_mask_disable::W)."]
pub type NMI_MASK_DISABLE = crate::Reg<nmi_mask_disable::NMI_MASK_DISABLE_SPEC>;
#[doc = "Core_0 NMI mask disable register"]
pub mod nmi_mask_disable;
#[doc = "Core_0 NMI mask enable register\n\nWrite-only, reset value `0`. Fields: [`W`](nmi_mask_enable::W)."]
pub type NMI_MASK_ENABLE = crate::Reg<nmi_mask_enable::NMI_MASK_ENABLE_SPEC>;
#[doc = "Core_0 NMI mask enable register"]
pub mod nmi_mask_enable;
#[doc = "Core_0 NMI mask phase register\n\nRead-only, reset value `0`. Fields: [`R`](nmi_mask_phase::R)."]
pub type NMI_MASK_PHASE = crate::Reg<nmi_mask_phase::NMI_MASK_PHASE_SPEC>;
#[doc = "Core_0 NMI mask phase register"]
pub mod nmi_mask_phase;
#[doc = "Core_0 NMI mask trigger address register\n\nRead-write, reset value `0`. Fields: [`R`](nmi_mask_trigger_addr::R), [`W`](nmi_mask_trigger_addr::W)."]
pub type NMI_MASK_TRIGGER_ADDR = crate::Reg<nmi_mask_trigger_addr::NMI_MASK_TRIGGER_ADDR_SPEC>;
#[doc = "Core_0 NMI mask trigger address register"]
pub mod nmi_mask_trigger_addr;
#[doc = "Status register of world switch of entry %s\n\nRead-write, reset value `0`. Fields: [`R`](statustable::R), [`W`](statustable::W)."]
pub type STATUSTABLE = crate::Reg<statustable::STATUSTABLE_SPEC>;
#[doc = "Status register of world switch of entry %s"]
pub mod statustable;
#[doc = "Status register of statustable current\n\nRead-write, reset value `0`. Fields: [`R`](statustable_current::R), [`W`](statustable_current::W)."]
pub type STATUSTABLE_CURRENT = crate::Reg<statustable_current::STATUSTABLE_CURRENT_SPEC>;
#[doc = "Status register of statustable current"]
pub mod statustable_current;
#[doc = "Core_0 configuration cancel register\n\nWrite-only, reset value `0`. Fields: [`W`](world_cancel::W)."]
pub type WORLD_CANCEL = crate::Reg<world_cancel::WORLD_CANCEL_SPEC>;
#[doc = "Core_0 configuration cancel register"]
pub mod world_cancel;
#[doc = "Core_0 dram0 and PIF world register\n\nRead-write, reset value `0`. Fields: [`R`](world_dram0_pif::R), [`W`](world_dram0_pif::W)."]
pub type WORLD_DRAM0_PIF = crate::Reg<world_dram0_pif::WORLD_DRAM0_PIF_SPEC>;
#[doc = "Core_0 dram0 and PIF world register"]
pub mod world_dram0_pif;
#[doc = "Core_0 Iram0 world register\n\nRead-write, reset value `0`. Fields: [`R`](world_iram0::R), [`W`](world_iram0::W)."]
pub type WORLD_IRAM0 = crate::Reg<world_iram0::WORLD_IRAM0_SPEC>;
#[doc = "Core_0 Iram0 world register"]
pub mod world_iram0;
#[doc = "Core_0 world status register\n\nRead-only, reset value `0`. Fields: [`R`](world_phase::R)."]
pub type WORLD_PHASE = crate::Reg<world_phase::WORLD_PHASE_SPEC>;
#[doc = "Core_0 world status register"]
pub mod world_phase;
#[doc = "Core_0 prepare world configuration Register\n\nRead-write, reset value `0`. Fields: [`R`](world_prepare::R), [`W`](world_prepare::W)."]
pub type WORLD_PREPARE = crate::Reg<world_prepare::WORLD_PREPARE_SPEC>;
#[doc = "Core_0 prepare world configuration Register"]
pub mod world_prepare;
#[doc = "Core_0 trigger address configuration Register\n\nRead-write, reset value `0`. Fields: [`R`](world_trigger_addr::R), [`W`](world_trigger_addr::W)."]
pub type WORLD_TRIGGER_ADDR = crate::Reg<world_trigger_addr::WORLD_TRIGGER_ADDR_SPEC>;
#[doc = "Core_0 trigger address configuration Register"]
pub mod world_trigger_addr;
#[doc = "Core_0 configuration update register\n\nWrite-only, reset value `0`. Fields: [`W`](world_update::W)."]
pub type WORLD_UPDATE = crate::Reg<world_update::WORLD_UPDATE_SPEC>;
#[doc = "Core_0 configuration update register"]
pub mod world_update;
