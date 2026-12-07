#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Filter banks for frame reception. Bank zero is for the BSSID and bank one for the RA. Each filter bank has registers for four interfaces."]
pub struct FILTER_BANK {
    ptr: *mut u8,
}
unsafe impl Send for FILTER_BANK {}
unsafe impl crate::FromPtr for FILTER_BANK {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl FILTER_BANK {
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
    #[doc = "0x00..0x10 - First 4 bytes of BSSID MAC address filter"]
    #[inline(always)]
    pub const fn addr_low(self, n: usize) -> ADDR_LOW {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <ADDR_LOW>::from_ptr(self.ptr.wrapping_add(0 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x10 - First 4 bytes of BSSID MAC address filter"]
    #[inline(always)]
    pub fn addr_low_iter(self) -> crate::ArrayIter<ADDR_LOW> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 8, 4) }
    }
    #[doc = "0x04..0x14 - last 2 bytes of BSSID MAC address filter"]
    #[inline(always)]
    pub const fn addr_high(self, n: usize) -> ADDR_HIGH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <ADDR_HIGH>::from_ptr(self.ptr.wrapping_add(4 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x04..0x14 - last 2 bytes of BSSID MAC address filter"]
    #[inline(always)]
    pub fn addr_high_iter(self) -> crate::ArrayIter<ADDR_HIGH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4), 8, 4) }
    }
    #[doc = "0x20..0x30 - First 4 bytes of BSSID MAC address filter mask"]
    #[inline(always)]
    pub const fn mask_low(self, n: usize) -> MASK_LOW {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <MASK_LOW>::from_ptr(self.ptr.wrapping_add(32 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x20..0x30 - First 4 bytes of BSSID MAC address filter mask"]
    #[inline(always)]
    pub fn mask_low_iter(self) -> crate::ArrayIter<MASK_LOW> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(32), 8, 4) }
    }
    #[doc = "0x24..0x34 - last 2 bytes of BSSID MAC address filter mask"]
    #[inline(always)]
    pub const fn mask_high(self, n: usize) -> MASK_HIGH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <MASK_HIGH>::from_ptr(self.ptr.wrapping_add(36 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x24..0x34 - last 2 bytes of BSSID MAC address filter mask"]
    #[inline(always)]
    pub fn mask_high_iter(self) -> crate::ArrayIter<MASK_HIGH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(36), 8, 4) }
    }
}
#[doc = "First 4 bytes of BSSID MAC address filter\n\nRead-write, reset value `0`. Fields: [`R`](addr_low::R), [`W`](addr_low::W)."]
pub type ADDR_LOW = crate::Reg<addr_low::ADDR_LOW_SPEC>;
#[doc = "First 4 bytes of BSSID MAC address filter"]
pub mod addr_low;
#[doc = "last 2 bytes of BSSID MAC address filter\n\nRead-write, reset value `0`. Fields: [`R`](addr_high::R), [`W`](addr_high::W)."]
pub type ADDR_HIGH = crate::Reg<addr_high::ADDR_HIGH_SPEC>;
#[doc = "last 2 bytes of BSSID MAC address filter"]
pub mod addr_high;
#[doc = "First 4 bytes of BSSID MAC address filter mask\n\nRead-write, reset value `0`. Fields: [`R`](mask_low::R), [`W`](mask_low::W)."]
pub type MASK_LOW = crate::Reg<mask_low::MASK_LOW_SPEC>;
#[doc = "First 4 bytes of BSSID MAC address filter mask"]
pub mod mask_low;
#[doc = "last 2 bytes of BSSID MAC address filter mask\n\nRead-write, reset value `0`. Fields: [`R`](mask_high::R), [`W`](mask_high::W)."]
pub type MASK_HIGH = crate::Reg<mask_high::MASK_HIGH_SPEC>;
#[doc = "last 2 bytes of BSSID MAC address filter mask"]
pub mod mask_high;
