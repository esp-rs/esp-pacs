#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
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
    #[doc = "0x00 - DMA configuration"]
    #[inline(always)]
    pub const fn slcconf0(self) -> SLCCONF0 {
        unsafe { <SLCCONF0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - SLC0 to slave raw interrupt status"]
    #[inline(always)]
    pub const fn slc0int_raw(self) -> SLC0INT_RAW {
        unsafe { <SLC0INT_RAW>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - SLC0 to slave masked interrupt status"]
    #[inline(always)]
    pub const fn slc0int_st(self) -> SLC0INT_ST {
        unsafe { <SLC0INT_ST>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - SLC0 to slave interrupt enable"]
    #[inline(always)]
    pub const fn slc0int_ena(self) -> SLC0INT_ENA {
        unsafe { <SLC0INT_ENA>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - SLC0 to slave interrupt clear"]
    #[inline(always)]
    pub const fn slc0int_clr(self) -> SLC0INT_CLR {
        unsafe { <SLC0INT_CLR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - SLC1 to slave raw interrupt status"]
    #[inline(always)]
    pub const fn slc1int_raw(self) -> SLC1INT_RAW {
        unsafe { <SLC1INT_RAW>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x20 - SLC1 to slave interrupt clear"]
    #[inline(always)]
    pub const fn slc1int_clr(self) -> SLC1INT_CLR {
        unsafe { <SLC1INT_CLR>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x3c - SLC0 RX linked list configuration"]
    #[inline(always)]
    pub const fn slc0rx_link(self) -> SLC0RX_LINK {
        unsafe { <SLC0RX_LINK>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - SLC0 RX linked list address"]
    #[inline(always)]
    pub const fn slc0rx_link_addr(self) -> SLC0RX_LINK_ADDR {
        unsafe { <SLC0RX_LINK_ADDR>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - SLC0 TX linked list configuration"]
    #[inline(always)]
    pub const fn slc0tx_link(self) -> SLC0TX_LINK {
        unsafe { <SLC0TX_LINK>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - SLC0 TX linked list address"]
    #[inline(always)]
    pub const fn slc0tx_link_addr(self) -> SLC0TX_LINK_ADDR {
        unsafe { <SLC0TX_LINK_ADDR>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - SLC1 RX linked list configuration"]
    #[inline(always)]
    pub const fn slc1rx_link(self) -> SLC1RX_LINK {
        unsafe { <SLC1RX_LINK>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - SLC1 RX linked list address"]
    #[inline(always)]
    pub const fn slc1rx_link_addr(self) -> SLC1RX_LINK_ADDR {
        unsafe { <SLC1RX_LINK_ADDR>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - SLC1 TX linked list configuration"]
    #[inline(always)]
    pub const fn slc1tx_link(self) -> SLC1TX_LINK {
        unsafe { <SLC1TX_LINK>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - SLC1 TX linked list address"]
    #[inline(always)]
    pub const fn slc1tx_link_addr(self) -> SLC1TX_LINK_ADDR {
        unsafe { <SLC1TX_LINK_ADDR>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Slave to host interrupt vector set"]
    #[inline(always)]
    pub const fn slcintvec_tohost(self) -> SLCINTVEC_TOHOST {
        unsafe { <SLCINTVEC_TOHOST>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x64 - SLC0 receiving buffer configuration"]
    #[inline(always)]
    pub const fn slc0token1(self) -> SLC0TOKEN1 {
        unsafe { <SLC0TOKEN1>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x6c - SLC1 receiving buffer configuration"]
    #[inline(always)]
    pub const fn slc1token1(self) -> SLC1TOKEN1 {
        unsafe { <SLC1TOKEN1>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - DMA configuration"]
    #[inline(always)]
    pub const fn slcconf1(self) -> SLCCONF1 {
        unsafe { <SLCCONF1>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0xa8 - DMA slave to host configuration register"]
    #[inline(always)]
    pub const fn slc_rx_dscr_conf(self) -> SLC_RX_DSCR_CONF {
        unsafe { <SLC_RX_DSCR_CONF>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xf4 - Length control of transmitting packets"]
    #[inline(always)]
    pub const fn slc0_len_conf(self) -> SLC0_LEN_CONF {
        unsafe { <SLC0_LEN_CONF>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - Length of transmitting packets"]
    #[inline(always)]
    pub const fn slc0_length(self) -> SLC0_LENGTH {
        unsafe { <SLC0_LENGTH>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0x14c - SLC1 to slave masked interrupt status"]
    #[inline(always)]
    pub const fn slc1int_st1(self) -> SLC1INT_ST1 {
        unsafe { <SLC1INT_ST1>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - SLC1 to slave interrupt enable"]
    #[inline(always)]
    pub const fn slc1int_ena1(self) -> SLC1INT_ENA1 {
        unsafe { <SLC1INT_ENA1>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - SLC0 AHB TX start address range"]
    #[inline(always)]
    pub const fn slc0_tx_sharemem_start(self) -> SLC0_TX_SHAREMEM_START {
        unsafe { <SLC0_TX_SHAREMEM_START>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - SLC0 AHB TX end address range"]
    #[inline(always)]
    pub const fn slc0_tx_sharemem_end(self) -> SLC0_TX_SHAREMEM_END {
        unsafe { <SLC0_TX_SHAREMEM_END>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - SLC0 AHB RX start address range"]
    #[inline(always)]
    pub const fn slc0_rx_sharemem_start(self) -> SLC0_RX_SHAREMEM_START {
        unsafe { <SLC0_RX_SHAREMEM_START>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - SLC0 AHB RX end address range"]
    #[inline(always)]
    pub const fn slc0_rx_sharemem_end(self) -> SLC0_RX_SHAREMEM_END {
        unsafe { <SLC0_RX_SHAREMEM_END>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - SLC1 AHB TX start address range"]
    #[inline(always)]
    pub const fn slc1_tx_sharemem_start(self) -> SLC1_TX_SHAREMEM_START {
        unsafe { <SLC1_TX_SHAREMEM_START>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - SLC1 AHB TX end address range"]
    #[inline(always)]
    pub const fn slc1_tx_sharemem_end(self) -> SLC1_TX_SHAREMEM_END {
        unsafe { <SLC1_TX_SHAREMEM_END>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - SLC1 AHB RX start address range"]
    #[inline(always)]
    pub const fn slc1_rx_sharemem_start(self) -> SLC1_RX_SHAREMEM_START {
        unsafe { <SLC1_RX_SHAREMEM_START>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - SLC1 AHB RX end address range"]
    #[inline(always)]
    pub const fn slc1_rx_sharemem_end(self) -> SLC1_RX_SHAREMEM_END {
        unsafe { <SLC1_RX_SHAREMEM_END>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x17c - DMA AHB burst type configuration"]
    #[inline(always)]
    pub const fn slc_burst_len(self) -> SLC_BURST_LEN {
        unsafe { <SLC_BURST_LEN>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
}
#[doc = "DMA configuration\n\nRead-write, reset value `0xff3c_ff00`. Fields: [`R`](slcconf0::R), [`W`](slcconf0::W)."]
pub type SLCCONF0 = crate::Reg<slcconf0::SLCCONF0_SPEC>;
#[doc = "DMA configuration"]
pub mod slcconf0;
#[doc = "SLC0 RX linked list configuration\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](slc0rx_link::R), [`W`](slc0rx_link::W)."]
pub type SLC0RX_LINK = crate::Reg<slc0rx_link::SLC0RX_LINK_SPEC>;
#[doc = "SLC0 RX linked list configuration"]
pub mod slc0rx_link;
#[doc = "SLC0 RX linked list address\n\nRead-write, reset value `0`. Fields: [`R`](slc0rx_link_addr::R), [`W`](slc0rx_link_addr::W)."]
pub type SLC0RX_LINK_ADDR = crate::Reg<slc0rx_link_addr::SLC0RX_LINK_ADDR_SPEC>;
#[doc = "SLC0 RX linked list address"]
pub mod slc0rx_link_addr;
#[doc = "SLC0 TX linked list configuration\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](slc0tx_link::R), [`W`](slc0tx_link::W)."]
pub type SLC0TX_LINK = crate::Reg<slc0tx_link::SLC0TX_LINK_SPEC>;
#[doc = "SLC0 TX linked list configuration"]
pub mod slc0tx_link;
#[doc = "SLC0 TX linked list address\n\nRead-write, reset value `0`. Fields: [`R`](slc0tx_link_addr::R), [`W`](slc0tx_link_addr::W)."]
pub type SLC0TX_LINK_ADDR = crate::Reg<slc0tx_link_addr::SLC0TX_LINK_ADDR_SPEC>;
#[doc = "SLC0 TX linked list address"]
pub mod slc0tx_link_addr;
#[doc = "SLC1 RX linked list configuration\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](slc1rx_link::R), [`W`](slc1rx_link::W)."]
pub type SLC1RX_LINK = crate::Reg<slc1rx_link::SLC1RX_LINK_SPEC>;
#[doc = "SLC1 RX linked list configuration"]
pub mod slc1rx_link;
#[doc = "SLC1 RX linked list address\n\nRead-write, reset value `0`. Fields: [`R`](slc1rx_link_addr::R), [`W`](slc1rx_link_addr::W)."]
pub type SLC1RX_LINK_ADDR = crate::Reg<slc1rx_link_addr::SLC1RX_LINK_ADDR_SPEC>;
#[doc = "SLC1 RX linked list address"]
pub mod slc1rx_link_addr;
#[doc = "SLC1 TX linked list configuration\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](slc1tx_link::R), [`W`](slc1tx_link::W)."]
pub type SLC1TX_LINK = crate::Reg<slc1tx_link::SLC1TX_LINK_SPEC>;
#[doc = "SLC1 TX linked list configuration"]
pub mod slc1tx_link;
#[doc = "SLC1 TX linked list address\n\nRead-write, reset value `0`. Fields: [`R`](slc1tx_link_addr::R), [`W`](slc1tx_link_addr::W)."]
pub type SLC1TX_LINK_ADDR = crate::Reg<slc1tx_link_addr::SLC1TX_LINK_ADDR_SPEC>;
#[doc = "SLC1 TX linked list address"]
pub mod slc1tx_link_addr;
#[doc = "SLC0 receiving buffer configuration\n\nRead-write, reset value `0`. Fields: [`R`](slc0token1::R), [`W`](slc0token1::W)."]
pub type SLC0TOKEN1 = crate::Reg<slc0token1::SLC0TOKEN1_SPEC>;
#[doc = "SLC0 receiving buffer configuration"]
pub mod slc0token1;
#[doc = "SLC1 receiving buffer configuration\n\nRead-write, reset value `0`. Fields: [`R`](slc1token1::R), [`W`](slc1token1::W)."]
pub type SLC1TOKEN1 = crate::Reg<slc1token1::SLC1TOKEN1_SPEC>;
#[doc = "SLC1 receiving buffer configuration"]
pub mod slc1token1;
#[doc = "DMA configuration\n\nRead-write, reset value `0x0030_0078`. Fields: [`R`](slcconf1::R), [`W`](slcconf1::W)."]
pub type SLCCONF1 = crate::Reg<slcconf1::SLCCONF1_SPEC>;
#[doc = "DMA configuration"]
pub mod slcconf1;
#[doc = "DMA slave to host configuration register\n\nRead-write, reset value `0x0203_701a`. Fields: [`R`](slc_rx_dscr_conf::R), [`W`](slc_rx_dscr_conf::W)."]
pub type SLC_RX_DSCR_CONF = crate::Reg<slc_rx_dscr_conf::SLC_RX_DSCR_CONF_SPEC>;
#[doc = "DMA slave to host configuration register"]
pub mod slc_rx_dscr_conf;
#[doc = "Length control of transmitting packets\n\nWrite-only, reset value `0x2000_0000`. Fields: [`W`](slc0_len_conf::W)."]
pub type SLC0_LEN_CONF = crate::Reg<slc0_len_conf::SLC0_LEN_CONF_SPEC>;
#[doc = "Length control of transmitting packets"]
pub mod slc0_len_conf;
#[doc = "SLC0 AHB TX start address range\n\nRead-write, reset value `0`. Fields: [`R`](slc0_tx_sharemem_start::R), [`W`](slc0_tx_sharemem_start::W)."]
pub type SLC0_TX_SHAREMEM_START = crate::Reg<slc0_tx_sharemem_start::SLC0_TX_SHAREMEM_START_SPEC>;
#[doc = "SLC0 AHB TX start address range"]
pub mod slc0_tx_sharemem_start;
#[doc = "SLC0 AHB TX end address range\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](slc0_tx_sharemem_end::R), [`W`](slc0_tx_sharemem_end::W)."]
pub type SLC0_TX_SHAREMEM_END = crate::Reg<slc0_tx_sharemem_end::SLC0_TX_SHAREMEM_END_SPEC>;
#[doc = "SLC0 AHB TX end address range"]
pub mod slc0_tx_sharemem_end;
#[doc = "SLC0 AHB RX start address range\n\nRead-write, reset value `0`. Fields: [`R`](slc0_rx_sharemem_start::R), [`W`](slc0_rx_sharemem_start::W)."]
pub type SLC0_RX_SHAREMEM_START = crate::Reg<slc0_rx_sharemem_start::SLC0_RX_SHAREMEM_START_SPEC>;
#[doc = "SLC0 AHB RX start address range"]
pub mod slc0_rx_sharemem_start;
#[doc = "SLC0 AHB RX end address range\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](slc0_rx_sharemem_end::R), [`W`](slc0_rx_sharemem_end::W)."]
pub type SLC0_RX_SHAREMEM_END = crate::Reg<slc0_rx_sharemem_end::SLC0_RX_SHAREMEM_END_SPEC>;
#[doc = "SLC0 AHB RX end address range"]
pub mod slc0_rx_sharemem_end;
#[doc = "SLC1 AHB TX start address range\n\nRead-write, reset value `0`. Fields: [`R`](slc1_tx_sharemem_start::R), [`W`](slc1_tx_sharemem_start::W)."]
pub type SLC1_TX_SHAREMEM_START = crate::Reg<slc1_tx_sharemem_start::SLC1_TX_SHAREMEM_START_SPEC>;
#[doc = "SLC1 AHB TX start address range"]
pub mod slc1_tx_sharemem_start;
#[doc = "SLC1 AHB TX end address range\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](slc1_tx_sharemem_end::R), [`W`](slc1_tx_sharemem_end::W)."]
pub type SLC1_TX_SHAREMEM_END = crate::Reg<slc1_tx_sharemem_end::SLC1_TX_SHAREMEM_END_SPEC>;
#[doc = "SLC1 AHB TX end address range"]
pub mod slc1_tx_sharemem_end;
#[doc = "SLC1 AHB RX start address range\n\nRead-write, reset value `0`. Fields: [`R`](slc1_rx_sharemem_start::R), [`W`](slc1_rx_sharemem_start::W)."]
pub type SLC1_RX_SHAREMEM_START = crate::Reg<slc1_rx_sharemem_start::SLC1_RX_SHAREMEM_START_SPEC>;
#[doc = "SLC1 AHB RX start address range"]
pub mod slc1_rx_sharemem_start;
#[doc = "SLC1 AHB RX end address range\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](slc1_rx_sharemem_end::R), [`W`](slc1_rx_sharemem_end::W)."]
pub type SLC1_RX_SHAREMEM_END = crate::Reg<slc1_rx_sharemem_end::SLC1_RX_SHAREMEM_END_SPEC>;
#[doc = "SLC1 AHB RX end address range"]
pub mod slc1_rx_sharemem_end;
#[doc = "DMA AHB burst type configuration\n\nRead-write, reset value `0x0f`. Fields: [`R`](slc_burst_len::R), [`W`](slc_burst_len::W)."]
pub type SLC_BURST_LEN = crate::Reg<slc_burst_len::SLC_BURST_LEN_SPEC>;
#[doc = "DMA AHB burst type configuration"]
pub mod slc_burst_len;
#[doc = "SLC0 to slave raw interrupt status\n\nRead-write, reset value `0`. Fields: [`R`](slc0int_raw::R), [`W`](slc0int_raw::W)."]
pub type SLC0INT_RAW = crate::Reg<slc0int_raw::SLC0INT_RAW_SPEC>;
#[doc = "SLC0 to slave raw interrupt status"]
pub mod slc0int_raw;
#[doc = "SLC0 to slave masked interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](slc0int_st::R)."]
pub type SLC0INT_ST = crate::Reg<slc0int_st::SLC0INT_ST_SPEC>;
#[doc = "SLC0 to slave masked interrupt status"]
pub mod slc0int_st;
#[doc = "SLC0 to slave interrupt enable\n\nRead-write, reset value `0`. Fields: [`R`](slc0int_ena::R), [`W`](slc0int_ena::W)."]
pub type SLC0INT_ENA = crate::Reg<slc0int_ena::SLC0INT_ENA_SPEC>;
#[doc = "SLC0 to slave interrupt enable"]
pub mod slc0int_ena;
#[doc = "SLC0 to slave interrupt clear\n\nWrite-only, reset value `0`. Fields: [`W`](slc0int_clr::W)."]
pub type SLC0INT_CLR = crate::Reg<slc0int_clr::SLC0INT_CLR_SPEC>;
#[doc = "SLC0 to slave interrupt clear"]
pub mod slc0int_clr;
#[doc = "SLC1 to slave raw interrupt status\n\nRead-write, reset value `0`. Fields: [`R`](slc1int_raw::R), [`W`](slc1int_raw::W)."]
pub type SLC1INT_RAW = crate::Reg<slc1int_raw::SLC1INT_RAW_SPEC>;
#[doc = "SLC1 to slave raw interrupt status"]
pub mod slc1int_raw;
#[doc = "SLC1 to slave interrupt clear\n\nWrite-only, reset value `0`. Fields: [`W`](slc1int_clr::W)."]
pub type SLC1INT_CLR = crate::Reg<slc1int_clr::SLC1INT_CLR_SPEC>;
#[doc = "SLC1 to slave interrupt clear"]
pub mod slc1int_clr;
#[doc = "Slave to host interrupt vector set\n\nWrite-only, reset value `0`. Fields: [`W`](slcintvec_tohost::W)."]
pub type SLCINTVEC_TOHOST = crate::Reg<slcintvec_tohost::SLCINTVEC_TOHOST_SPEC>;
#[doc = "Slave to host interrupt vector set"]
pub mod slcintvec_tohost;
#[doc = "SLC1 to slave masked interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](slc1int_st1::R)."]
pub type SLC1INT_ST1 = crate::Reg<slc1int_st1::SLC1INT_ST1_SPEC>;
#[doc = "SLC1 to slave masked interrupt status"]
pub mod slc1int_st1;
#[doc = "SLC1 to slave interrupt enable\n\nRead-write, reset value `0`. Fields: [`R`](slc1int_ena1::R), [`W`](slc1int_ena1::W)."]
pub type SLC1INT_ENA1 = crate::Reg<slc1int_ena1::SLC1INT_ENA1_SPEC>;
#[doc = "SLC1 to slave interrupt enable"]
pub mod slc1int_ena1;
#[doc = "Length of transmitting packets\n\nRead-only, reset value `0`. Fields: [`R`](slc0_length::R)."]
pub type SLC0_LENGTH = crate::Reg<slc0_length::SLC0_LENGTH_SPEC>;
#[doc = "Length of transmitting packets"]
pub mod slc0_length;
