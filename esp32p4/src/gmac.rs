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
    #[doc = "0x00 - MAC configuration"]
    #[inline(always)]
    pub const fn config(self) -> CONFIG {
        unsafe { <CONFIG>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Frame filter settings"]
    #[inline(always)]
    pub const fn ff(self) -> FF {
        unsafe { <FF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x10 - PHY configuration access"]
    #[inline(always)]
    pub const fn gmiiaddr(self) -> GMIIADDR {
        unsafe { <GMIIADDR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - PHY data read write"]
    #[inline(always)]
    pub const fn miidata(self) -> MIIDATA {
        unsafe { <MIIDATA>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Frame flow control"]
    #[inline(always)]
    pub const fn fc(self) -> FC {
        unsafe { <FC>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x24 - Status debugging bits"]
    #[inline(always)]
    pub const fn debug(self) -> DEBUG {
        unsafe { <DEBUG>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - The MSB (31st bit) must be zero.Bit j\\[30:0\\] is the byte mask. If Bit 1/2/3/4 (byte number) of the byte mask is set the CRC block processes the Filter 1/2/3/4 Offset + j of the incoming packet(PWKPTR is 0/1/2/3).RWKPTR is 0:Filter 0 Byte Mask .RWKPTR is 1:Filter 1 Byte Mask RWKPTR is 2:Filter 2 Byte Mask RWKPTR is 3:Filter 3 Byte Mask RWKPTR is 4:Bit 3/11/19/27 specifies the address type defining the destination address type of the pattern.When the bit is set the pattern applies to only multicast packets"]
    #[inline(always)]
    pub const fn pmt_rwuffr(self) -> PMT_RWUFFR {
        unsafe { <PMT_RWUFFR>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - PMT Control and Status"]
    #[inline(always)]
    pub const fn pmt_csr(self) -> PMT_CSR {
        unsafe { <PMT_CSR>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - LPI Control and Status"]
    #[inline(always)]
    pub const fn lpi_crs(self) -> LPI_CRS {
        unsafe { <LPI_CRS>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - LPI Timers Control"]
    #[inline(always)]
    pub const fn lpitimerscontrol(self) -> LPITIMERSCONTROL {
        unsafe { <LPITIMERSCONTROL>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Interrupt status"]
    #[inline(always)]
    pub const fn ints(self) -> INTS {
        unsafe { <INTS>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Interrupt mask"]
    #[inline(always)]
    pub const fn intmask(self) -> INTMASK {
        unsafe { <INTMASK>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Upper 16 bits of the first 6-byte MAC address"]
    #[inline(always)]
    pub const fn addr0high(self) -> ADDR0HIGH {
        unsafe { <ADDR0HIGH>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - This field contains the lower 32 bits of the first 6-byte MAC address. This is used by the MAC for filtering the received frames and inserting the MAC address in the Transmit Flow Control (Pause) Frames."]
    #[inline(always)]
    pub const fn addr0low(self) -> ADDR0LOW {
        unsafe { <ADDR0LOW>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Upper 16 bits of the second 6-byte MAC address"]
    #[inline(always)]
    pub const fn addr1high(self) -> ADDR1HIGH {
        unsafe { <ADDR1HIGH>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - This field contains the lower 32 bits of the second 6-byte MAC address.The content of this field is undefined so the register needs to be configured after the initialization Process."]
    #[inline(always)]
    pub const fn addr1low(self) -> ADDR1LOW {
        unsafe { <ADDR1LOW>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Upper 16 bits of the third 6-byte MAC address"]
    #[inline(always)]
    pub const fn addr2high(self) -> ADDR2HIGH {
        unsafe { <ADDR2HIGH>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - This field contains the lower 32 bits of the third 6-byte MAC address. The content of this field is undefined so the register needs to be configured after the initialization process."]
    #[inline(always)]
    pub const fn addr2low(self) -> ADDR2LOW {
        unsafe { <ADDR2LOW>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Upper 16 bits of the fourth 6-byte MAC address"]
    #[inline(always)]
    pub const fn addr3high(self) -> ADDR3HIGH {
        unsafe { <ADDR3HIGH>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - This field contains the lower 32 bits of the fourth 6-byte MAC address.The content of this field is undefined so the register needs to be configured after the initialization Process."]
    #[inline(always)]
    pub const fn addr3low(self) -> ADDR3LOW {
        unsafe { <ADDR3LOW>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - Upper 16 bits of the fifth 6-byte MAC address"]
    #[inline(always)]
    pub const fn addr4high(self) -> ADDR4HIGH {
        unsafe { <ADDR4HIGH>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - This field contains the lower 32 bits of the fifth 6-byte MAC address. The content of this field is undefined so the register needs to be configured after the initialization process."]
    #[inline(always)]
    pub const fn addr4low(self) -> ADDR4LOW {
        unsafe { <ADDR4LOW>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - Upper 16 bits of the sixth 6-byte MAC address"]
    #[inline(always)]
    pub const fn addr5high(self) -> ADDR5HIGH {
        unsafe { <ADDR5HIGH>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - This field contains the lower 32 bits of the sixth 6-byte MAC address. The content of this field is undefined so the register needs to be configured after the initialization process."]
    #[inline(always)]
    pub const fn addr5low(self) -> ADDR5LOW {
        unsafe { <ADDR5LOW>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - Upper 16 bits of the seventh 6-byte MAC address"]
    #[inline(always)]
    pub const fn addr6high(self) -> ADDR6HIGH {
        unsafe { <ADDR6HIGH>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - This field contains the lower 32 bits of the seventh 6-byte MAC address.The content of this field is undefined so the register needs to be configured after the initialization Process."]
    #[inline(always)]
    pub const fn addr6low(self) -> ADDR6LOW {
        unsafe { <ADDR6LOW>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - Upper 16 bits of the eighth 6-byte MAC address"]
    #[inline(always)]
    pub const fn addr7high(self) -> ADDR7HIGH {
        unsafe { <ADDR7HIGH>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - This field contains the lower 32 bits of the eighth 6-byte MAC address.The content of this field is undefined so the register needs to be configured after the initialization Process."]
    #[inline(always)]
    pub const fn addr7low(self) -> ADDR7LOW {
        unsafe { <ADDR7LOW>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0xd8 - Link communication status"]
    #[inline(always)]
    pub const fn cstatus(self) -> CSTATUS {
        unsafe { <CSTATUS>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - Watchdog timeout control"]
    #[inline(always)]
    pub const fn wdogto(self) -> WDOGTO {
        unsafe { <WDOGTO>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
}
#[doc = "MAC configuration\n\nRead-write, reset value `0`. Fields: [`R`](config::R), [`W`](config::W)."]
pub type CONFIG = crate::Reg<config::CONFIG_SPEC>;
#[doc = "MAC configuration"]
pub mod config;
#[doc = "Frame filter settings\n\nRead-write, reset value `0`. Fields: [`R`](ff::R), [`W`](ff::W)."]
pub type FF = crate::Reg<ff::FF_SPEC>;
#[doc = "Frame filter settings"]
pub mod ff;
#[doc = "PHY configuration access\n\nRead-write, reset value `0`. Fields: [`R`](gmiiaddr::R), [`W`](gmiiaddr::W)."]
pub type GMIIADDR = crate::Reg<gmiiaddr::GMIIADDR_SPEC>;
#[doc = "PHY configuration access"]
pub mod gmiiaddr;
#[doc = "PHY data read write\n\nRead-write, reset value `0`. Fields: [`R`](miidata::R), [`W`](miidata::W)."]
pub type MIIDATA = crate::Reg<miidata::MIIDATA_SPEC>;
#[doc = "PHY data read write"]
pub mod miidata;
#[doc = "Frame flow control\n\nRead-write, reset value `0`. Fields: [`R`](fc::R), [`W`](fc::W)."]
pub type FC = crate::Reg<fc::FC_SPEC>;
#[doc = "Frame flow control"]
pub mod fc;
#[doc = "Status debugging bits\n\nRead-only, reset value `0`. Fields: [`R`](debug::R)."]
pub type DEBUG = crate::Reg<debug::DEBUG_SPEC>;
#[doc = "Status debugging bits"]
pub mod debug;
#[doc = "The MSB (31st bit) must be zero.Bit j\\[30:0\\] is the byte mask. If Bit 1/2/3/4 (byte number) of the byte mask is set the CRC block processes the Filter 1/2/3/4 Offset + j of the incoming packet(PWKPTR is 0/1/2/3).RWKPTR is 0:Filter 0 Byte Mask .RWKPTR is 1:Filter 1 Byte Mask RWKPTR is 2:Filter 2 Byte Mask RWKPTR is 3:Filter 3 Byte Mask RWKPTR is 4:Bit 3/11/19/27 specifies the address type defining the destination address type of the pattern.When the bit is set the pattern applies to only multicast packets\n\nRead-only, reset value `0`. Fields: [`R`](pmt_rwuffr::R)."]
pub type PMT_RWUFFR = crate::Reg<pmt_rwuffr::PMT_RWUFFR_SPEC>;
#[doc = "The MSB (31st bit) must be zero.Bit j\\[30:0\\] is the byte mask. If Bit 1/2/3/4 (byte number) of the byte mask is set the CRC block processes the Filter 1/2/3/4 Offset + j of the incoming packet(PWKPTR is 0/1/2/3).RWKPTR is 0:Filter 0 Byte Mask .RWKPTR is 1:Filter 1 Byte Mask RWKPTR is 2:Filter 2 Byte Mask RWKPTR is 3:Filter 3 Byte Mask RWKPTR is 4:Bit 3/11/19/27 specifies the address type defining the destination address type of the pattern.When the bit is set the pattern applies to only multicast packets"]
pub mod pmt_rwuffr;
#[doc = "PMT Control and Status\n\nRead-only, reset value `0`. Fields: [`R`](pmt_csr::R)."]
pub type PMT_CSR = crate::Reg<pmt_csr::PMT_CSR_SPEC>;
#[doc = "PMT Control and Status"]
pub mod pmt_csr;
#[doc = "LPI Control and Status\n\nRead-only, reset value `0`. Fields: [`R`](lpi_crs::R)."]
pub type LPI_CRS = crate::Reg<lpi_crs::LPI_CRS_SPEC>;
#[doc = "LPI Control and Status"]
pub mod lpi_crs;
#[doc = "LPI Timers Control\n\nRead-only, reset value `0`. Fields: [`R`](lpitimerscontrol::R)."]
pub type LPITIMERSCONTROL = crate::Reg<lpitimerscontrol::LPITIMERSCONTROL_SPEC>;
#[doc = "LPI Timers Control"]
pub mod lpitimerscontrol;
#[doc = "Interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](ints::R)."]
pub type INTS = crate::Reg<ints::INTS_SPEC>;
#[doc = "Interrupt status"]
pub mod ints;
#[doc = "Interrupt mask\n\nRead-write, reset value `0`. Fields: [`R`](intmask::R), [`W`](intmask::W)."]
pub type INTMASK = crate::Reg<intmask::INTMASK_SPEC>;
#[doc = "Interrupt mask"]
pub mod intmask;
#[doc = "Upper 16 bits of the first 6-byte MAC address\n\nRead-write, reset value `0`. Fields: [`R`](addr0high::R), [`W`](addr0high::W)."]
pub type ADDR0HIGH = crate::Reg<addr0high::ADDR0HIGH_SPEC>;
#[doc = "Upper 16 bits of the first 6-byte MAC address"]
pub mod addr0high;
#[doc = "This field contains the lower 32 bits of the first 6-byte MAC address. This is used by the MAC for filtering the received frames and inserting the MAC address in the Transmit Flow Control (Pause) Frames.\n\nRead-write, reset value `0`. Fields: [`R`](addr0low::R), [`W`](addr0low::W)."]
pub type ADDR0LOW = crate::Reg<addr0low::ADDR0LOW_SPEC>;
#[doc = "This field contains the lower 32 bits of the first 6-byte MAC address. This is used by the MAC for filtering the received frames and inserting the MAC address in the Transmit Flow Control (Pause) Frames."]
pub mod addr0low;
#[doc = "Upper 16 bits of the second 6-byte MAC address\n\nRead-write, reset value `0`. Fields: [`R`](addr1high::R), [`W`](addr1high::W)."]
pub type ADDR1HIGH = crate::Reg<addr1high::ADDR1HIGH_SPEC>;
#[doc = "Upper 16 bits of the second 6-byte MAC address"]
pub mod addr1high;
#[doc = "This field contains the lower 32 bits of the second 6-byte MAC address.The content of this field is undefined so the register needs to be configured after the initialization Process.\n\nRead-write, reset value `0`. Fields: [`R`](addr1low::R), [`W`](addr1low::W)."]
pub type ADDR1LOW = crate::Reg<addr1low::ADDR1LOW_SPEC>;
#[doc = "This field contains the lower 32 bits of the second 6-byte MAC address.The content of this field is undefined so the register needs to be configured after the initialization Process."]
pub mod addr1low;
#[doc = "Upper 16 bits of the third 6-byte MAC address\n\nRead-write, reset value `0`. Fields: [`R`](addr2high::R), [`W`](addr2high::W)."]
pub type ADDR2HIGH = crate::Reg<addr2high::ADDR2HIGH_SPEC>;
#[doc = "Upper 16 bits of the third 6-byte MAC address"]
pub mod addr2high;
#[doc = "This field contains the lower 32 bits of the third 6-byte MAC address. The content of this field is undefined so the register needs to be configured after the initialization process.\n\nRead-write, reset value `0`. Fields: [`R`](addr2low::R), [`W`](addr2low::W)."]
pub type ADDR2LOW = crate::Reg<addr2low::ADDR2LOW_SPEC>;
#[doc = "This field contains the lower 32 bits of the third 6-byte MAC address. The content of this field is undefined so the register needs to be configured after the initialization process."]
pub mod addr2low;
#[doc = "Upper 16 bits of the fourth 6-byte MAC address\n\nRead-write, reset value `0`. Fields: [`R`](addr3high::R), [`W`](addr3high::W)."]
pub type ADDR3HIGH = crate::Reg<addr3high::ADDR3HIGH_SPEC>;
#[doc = "Upper 16 bits of the fourth 6-byte MAC address"]
pub mod addr3high;
#[doc = "This field contains the lower 32 bits of the fourth 6-byte MAC address.The content of this field is undefined so the register needs to be configured after the initialization Process.\n\nRead-write, reset value `0`. Fields: [`R`](addr3low::R), [`W`](addr3low::W)."]
pub type ADDR3LOW = crate::Reg<addr3low::ADDR3LOW_SPEC>;
#[doc = "This field contains the lower 32 bits of the fourth 6-byte MAC address.The content of this field is undefined so the register needs to be configured after the initialization Process."]
pub mod addr3low;
#[doc = "Upper 16 bits of the fifth 6-byte MAC address\n\nRead-write, reset value `0`. Fields: [`R`](addr4high::R), [`W`](addr4high::W)."]
pub type ADDR4HIGH = crate::Reg<addr4high::ADDR4HIGH_SPEC>;
#[doc = "Upper 16 bits of the fifth 6-byte MAC address"]
pub mod addr4high;
#[doc = "This field contains the lower 32 bits of the fifth 6-byte MAC address. The content of this field is undefined so the register needs to be configured after the initialization process.\n\nRead-write, reset value `0`. Fields: [`R`](addr4low::R), [`W`](addr4low::W)."]
pub type ADDR4LOW = crate::Reg<addr4low::ADDR4LOW_SPEC>;
#[doc = "This field contains the lower 32 bits of the fifth 6-byte MAC address. The content of this field is undefined so the register needs to be configured after the initialization process."]
pub mod addr4low;
#[doc = "Upper 16 bits of the sixth 6-byte MAC address\n\nRead-write, reset value `0`. Fields: [`R`](addr5high::R), [`W`](addr5high::W)."]
pub type ADDR5HIGH = crate::Reg<addr5high::ADDR5HIGH_SPEC>;
#[doc = "Upper 16 bits of the sixth 6-byte MAC address"]
pub mod addr5high;
#[doc = "This field contains the lower 32 bits of the sixth 6-byte MAC address. The content of this field is undefined so the register needs to be configured after the initialization process.\n\nRead-write, reset value `0`. Fields: [`R`](addr5low::R), [`W`](addr5low::W)."]
pub type ADDR5LOW = crate::Reg<addr5low::ADDR5LOW_SPEC>;
#[doc = "This field contains the lower 32 bits of the sixth 6-byte MAC address. The content of this field is undefined so the register needs to be configured after the initialization process."]
pub mod addr5low;
#[doc = "Upper 16 bits of the seventh 6-byte MAC address\n\nRead-write, reset value `0`. Fields: [`R`](addr6high::R), [`W`](addr6high::W)."]
pub type ADDR6HIGH = crate::Reg<addr6high::ADDR6HIGH_SPEC>;
#[doc = "Upper 16 bits of the seventh 6-byte MAC address"]
pub mod addr6high;
#[doc = "This field contains the lower 32 bits of the seventh 6-byte MAC address.The content of this field is undefined so the register needs to be configured after the initialization Process.\n\nRead-write, reset value `0`. Fields: [`R`](addr6low::R), [`W`](addr6low::W)."]
pub type ADDR6LOW = crate::Reg<addr6low::ADDR6LOW_SPEC>;
#[doc = "This field contains the lower 32 bits of the seventh 6-byte MAC address.The content of this field is undefined so the register needs to be configured after the initialization Process."]
pub mod addr6low;
#[doc = "Upper 16 bits of the eighth 6-byte MAC address\n\nRead-write, reset value `0`. Fields: [`R`](addr7high::R), [`W`](addr7high::W)."]
pub type ADDR7HIGH = crate::Reg<addr7high::ADDR7HIGH_SPEC>;
#[doc = "Upper 16 bits of the eighth 6-byte MAC address"]
pub mod addr7high;
#[doc = "This field contains the lower 32 bits of the eighth 6-byte MAC address.The content of this field is undefined so the register needs to be configured after the initialization Process.\n\nRead-write, reset value `0`. Fields: [`R`](addr7low::R), [`W`](addr7low::W)."]
pub type ADDR7LOW = crate::Reg<addr7low::ADDR7LOW_SPEC>;
#[doc = "This field contains the lower 32 bits of the eighth 6-byte MAC address.The content of this field is undefined so the register needs to be configured after the initialization Process."]
pub mod addr7low;
#[doc = "Link communication status\n\nRead-only, reset value `0`. Fields: [`R`](cstatus::R)."]
pub type CSTATUS = crate::Reg<cstatus::CSTATUS_SPEC>;
#[doc = "Link communication status"]
pub mod cstatus;
#[doc = "Watchdog timeout control\n\nRead-write, reset value `0`. Fields: [`R`](wdogto::R), [`W`](wdogto::W)."]
pub type WDOGTO = crate::Reg<wdogto::WDOGTO_SPEC>;
#[doc = "Watchdog timeout control"]
pub mod wdogto;
