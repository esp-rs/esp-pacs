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
    #[doc = "0x00 - Bus mode configuration"]
    #[inline(always)]
    pub const fn dmabusmode(self) -> DMABUSMODE {
        unsafe { <DMABUSMODE>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Used by the host to instruct the DMA to poll the Transmit Descriptor list"]
    #[inline(always)]
    pub const fn dmatxpolldemand(self) -> DMATXPOLLDEMAND {
        unsafe { <DMATXPOLLDEMAND>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Used by the host to instruct the DMA to poll the Receive Descriptor list"]
    #[inline(always)]
    pub const fn dmarxpolldemand(self) -> DMARXPOLLDEMAND {
        unsafe { <DMARXPOLLDEMAND>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Points the DMA to the start of the Receive Descriptor list"]
    #[inline(always)]
    pub const fn dmarxbaseaddr(self) -> DMARXBASEADDR {
        unsafe { <DMARXBASEADDR>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Points the DMA to the start of the Transmit Descriptor list"]
    #[inline(always)]
    pub const fn dmatxbaseaddr(self) -> DMATXBASEADDR {
        unsafe { <DMATXBASEADDR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - State of interrupts, errors and other events"]
    #[inline(always)]
    pub const fn dmastatus(self) -> DMASTATUS {
        unsafe { <DMASTATUS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Receive and Transmit operating modes and command"]
    #[inline(always)]
    pub const fn dmaoperation_mode(self) -> DMAOPERATION_MODE {
        unsafe { <DMAOPERATION_MODE>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Enable / disable interrupts"]
    #[inline(always)]
    pub const fn dmain_en(self) -> DMAIN_EN {
        unsafe { <DMAIN_EN>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Missed Frame and Buffer Overflow Counter Register"]
    #[inline(always)]
    pub const fn dmamissedfr(self) -> DMAMISSEDFR {
        unsafe { <DMAMISSEDFR>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Watchdog timer count on receive"]
    #[inline(always)]
    pub const fn dmarintwdtimer(self) -> DMARINTWDTIMER {
        unsafe { <DMARINTWDTIMER>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x48 - Points to the start of current Transmit Descriptor read by the DMA"]
    #[inline(always)]
    pub const fn dmatxcurrdesc(self) -> DMATXCURRDESC {
        unsafe { <DMATXCURRDESC>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Points to the start of current Receive Descriptor read by the DMA"]
    #[inline(always)]
    pub const fn dmarxcurrdesc(self) -> DMARXCURRDESC {
        unsafe { <DMARXCURRDESC>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Points to the current Transmit Buffer address read by the DMA"]
    #[inline(always)]
    pub const fn dmatxcurraddr_buf(self) -> DMATXCURRADDR_BUF {
        unsafe { <DMATXCURRADDR_BUF>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Points to the current Receive Buffer address read by the DMA"]
    #[inline(always)]
    pub const fn dmarxcurraddr_buf(self) -> DMARXCURRADDR_BUF {
        unsafe { <DMARXCURRADDR_BUF>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
}
#[doc = "Bus mode configuration\n\nRead-write, reset value `0x0002_0101`. Fields: [`R`](dmabusmode::R), [`W`](dmabusmode::W)."]
pub type DMABUSMODE = crate::Reg<dmabusmode::DMABUSMODE_SPEC>;
#[doc = "Bus mode configuration"]
pub mod dmabusmode;
#[doc = "Used by the host to instruct the DMA to poll the Transmit Descriptor list\n\nRead-only, reset value `0`. Fields: [`R`](dmatxpolldemand::R)."]
pub type DMATXPOLLDEMAND = crate::Reg<dmatxpolldemand::DMATXPOLLDEMAND_SPEC>;
#[doc = "Used by the host to instruct the DMA to poll the Transmit Descriptor list"]
pub mod dmatxpolldemand;
#[doc = "Used by the host to instruct the DMA to poll the Receive Descriptor list\n\nRead-only, reset value `0`. Fields: [`R`](dmarxpolldemand::R)."]
pub type DMARXPOLLDEMAND = crate::Reg<dmarxpolldemand::DMARXPOLLDEMAND_SPEC>;
#[doc = "Used by the host to instruct the DMA to poll the Receive Descriptor list"]
pub mod dmarxpolldemand;
#[doc = "Points the DMA to the start of the Receive Descriptor list\n\nRead-write, reset value `0`. Fields: [`R`](dmarxbaseaddr::R), [`W`](dmarxbaseaddr::W)."]
pub type DMARXBASEADDR = crate::Reg<dmarxbaseaddr::DMARXBASEADDR_SPEC>;
#[doc = "Points the DMA to the start of the Receive Descriptor list"]
pub mod dmarxbaseaddr;
#[doc = "Points the DMA to the start of the Transmit Descriptor list\n\nRead-write, reset value `0`. Fields: [`R`](dmatxbaseaddr::R), [`W`](dmatxbaseaddr::W)."]
pub type DMATXBASEADDR = crate::Reg<dmatxbaseaddr::DMATXBASEADDR_SPEC>;
#[doc = "Points the DMA to the start of the Transmit Descriptor list"]
pub mod dmatxbaseaddr;
#[doc = "State of interrupts, errors and other events\n\nRead-write, reset value `0`. Fields: [`R`](dmastatus::R), [`W`](dmastatus::W)."]
pub type DMASTATUS = crate::Reg<dmastatus::DMASTATUS_SPEC>;
#[doc = "State of interrupts, errors and other events"]
pub mod dmastatus;
#[doc = "Receive and Transmit operating modes and command\n\nRead-write, reset value `0`. Fields: [`R`](dmaoperation_mode::R), [`W`](dmaoperation_mode::W)."]
pub type DMAOPERATION_MODE = crate::Reg<dmaoperation_mode::DMAOPERATION_MODE_SPEC>;
#[doc = "Receive and Transmit operating modes and command"]
pub mod dmaoperation_mode;
#[doc = "Enable / disable interrupts\n\nRead-write, reset value `0`. Fields: [`R`](dmain_en::R), [`W`](dmain_en::W)."]
pub type DMAIN_EN = crate::Reg<dmain_en::DMAIN_EN_SPEC>;
#[doc = "Enable / disable interrupts"]
pub mod dmain_en;
#[doc = "Missed Frame and Buffer Overflow Counter Register\n\nRead-write, reset value `0`. Fields: [`R`](dmamissedfr::R), [`W`](dmamissedfr::W)."]
pub type DMAMISSEDFR = crate::Reg<dmamissedfr::DMAMISSEDFR_SPEC>;
#[doc = "Missed Frame and Buffer Overflow Counter Register"]
pub mod dmamissedfr;
#[doc = "Watchdog timer count on receive\n\nRead-write, reset value `0`. Fields: [`R`](dmarintwdtimer::R), [`W`](dmarintwdtimer::W)."]
pub type DMARINTWDTIMER = crate::Reg<dmarintwdtimer::DMARINTWDTIMER_SPEC>;
#[doc = "Watchdog timer count on receive"]
pub mod dmarintwdtimer;
#[doc = "Points to the start of current Transmit Descriptor read by the DMA\n\nRead-only, reset value `0`. Fields: [`R`](dmatxcurrdesc::R)."]
pub type DMATXCURRDESC = crate::Reg<dmatxcurrdesc::DMATXCURRDESC_SPEC>;
#[doc = "Points to the start of current Transmit Descriptor read by the DMA"]
pub mod dmatxcurrdesc;
#[doc = "Points to the start of current Receive Descriptor read by the DMA\n\nRead-only, reset value `0`. Fields: [`R`](dmarxcurrdesc::R)."]
pub type DMARXCURRDESC = crate::Reg<dmarxcurrdesc::DMARXCURRDESC_SPEC>;
#[doc = "Points to the start of current Receive Descriptor read by the DMA"]
pub mod dmarxcurrdesc;
#[doc = "Points to the current Transmit Buffer address read by the DMA\n\nRead-only, reset value `0`. Fields: [`R`](dmatxcurraddr_buf::R)."]
pub type DMATXCURRADDR_BUF = crate::Reg<dmatxcurraddr_buf::DMATXCURRADDR_BUF_SPEC>;
#[doc = "Points to the current Transmit Buffer address read by the DMA"]
pub mod dmatxcurraddr_buf;
#[doc = "Points to the current Receive Buffer address read by the DMA\n\nRead-only, reset value `0`. Fields: [`R`](dmarxcurraddr_buf::R)."]
pub type DMARXCURRADDR_BUF = crate::Reg<dmarxcurraddr_buf::DMARXCURRADDR_BUF_SPEC>;
#[doc = "Points to the current Receive Buffer address read by the DMA"]
pub mod dmarxcurraddr_buf;
