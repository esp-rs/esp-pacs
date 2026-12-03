#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster INF%s, containing INF?_EXTEND_ADDR0, INF?_EXTEND_ADDR1, INF?_PAN_ID, INF?_SHORT_ADDR"]
pub struct INF {
    ptr: *mut u8,
}
unsafe impl Send for INF {}
unsafe impl crate::FromPtr for INF {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl INF {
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
    #[doc = "0x00 - INF0_SHORT_ADDR"]
    #[inline(always)]
    pub const fn short_addr(self) -> SHORT_ADDR {
        unsafe { <SHORT_ADDR>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - INF0_PAN_ID"]
    #[inline(always)]
    pub const fn pan_id(self) -> PAN_ID {
        unsafe { <PAN_ID>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - INF0_EXTEND_ADDR0"]
    #[inline(always)]
    pub const fn extend_addr0(self) -> EXTEND_ADDR0 {
        unsafe { <EXTEND_ADDR0>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - INF0_EXTEND_ADDR1"]
    #[inline(always)]
    pub const fn extend_addr1(self) -> EXTEND_ADDR1 {
        unsafe { <EXTEND_ADDR1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
}
#[doc = "INF0_EXTEND_ADDR0\n\nRead-write, reset value `0`. Fields: [`R`](extend_addr0::R), [`W`](extend_addr0::W)."]
pub type EXTEND_ADDR0 = crate::Reg<extend_addr0::EXTEND_ADDR0_SPEC>;
#[doc = "INF0_EXTEND_ADDR0"]
pub mod extend_addr0;
#[doc = "INF0_EXTEND_ADDR1\n\nRead-write, reset value `0`. Fields: [`R`](extend_addr1::R), [`W`](extend_addr1::W)."]
pub type EXTEND_ADDR1 = crate::Reg<extend_addr1::EXTEND_ADDR1_SPEC>;
#[doc = "INF0_EXTEND_ADDR1"]
pub mod extend_addr1;
#[doc = "INF0_PAN_ID\n\nRead-write, reset value `0`. Fields: [`R`](pan_id::R), [`W`](pan_id::W)."]
pub type PAN_ID = crate::Reg<pan_id::PAN_ID_SPEC>;
#[doc = "INF0_PAN_ID"]
pub mod pan_id;
#[doc = "INF0_SHORT_ADDR\n\nRead-write, reset value `0`. Fields: [`R`](short_addr::R), [`W`](short_addr::W)."]
pub type SHORT_ADDR = crate::Reg<short_addr::SHORT_ADDR_SPEC>;
#[doc = "INF0_SHORT_ADDR"]
pub mod short_addr;
