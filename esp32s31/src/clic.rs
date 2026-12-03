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
    #[doc = "0x00 - "]
    #[inline(always)]
    pub const fn int_config(self) -> INT_CONFIG {
        unsafe { <INT_CONFIG>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn int_info(self) -> INT_INFO {
        unsafe { <INT_INFO>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn int_thresh(self) -> INT_THRESH {
        unsafe { <INT_THRESH>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x1000..0x1030 - Interrupt pending register."]
    #[inline(always)]
    pub const fn int_ip(self, n: usize) -> INT_IP {
        #[allow(clippy::no_effect)]
        [(); 48][n];
        unsafe { <INT_IP>::from_ptr(self.ptr.wrapping_add(4096 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1000..0x1030 - Interrupt pending register."]
    #[inline(always)]
    pub fn int_ip_iter(self) -> crate::ArrayIter<INT_IP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4096), 4, 48) }
    }
    #[doc = "0x1001..0x1031 - Interrupt enable register."]
    #[inline(always)]
    pub const fn int_ie(self, n: usize) -> INT_IE {
        #[allow(clippy::no_effect)]
        [(); 48][n];
        unsafe { <INT_IE>::from_ptr(self.ptr.wrapping_add(4097 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1001..0x1031 - Interrupt enable register."]
    #[inline(always)]
    pub fn int_ie_iter(self) -> crate::ArrayIter<INT_IE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4097), 4, 48) }
    }
    #[doc = "0x1002..0x1032 - Interrupt attribute register."]
    #[inline(always)]
    pub const fn int_attr(self, n: usize) -> INT_ATTR {
        #[allow(clippy::no_effect)]
        [(); 48][n];
        unsafe { <INT_ATTR>::from_ptr(self.ptr.wrapping_add(4098 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1002..0x1032 - Interrupt attribute register."]
    #[inline(always)]
    pub fn int_attr_iter(self) -> crate::ArrayIter<INT_ATTR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4098), 4, 48) }
    }
    #[doc = "0x1003..0x1033 - Interrupt level control register."]
    #[inline(always)]
    pub const fn int_ctl(self, n: usize) -> INT_CTL {
        #[allow(clippy::no_effect)]
        [(); 48][n];
        unsafe { <INT_CTL>::from_ptr(self.ptr.wrapping_add(4099 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1003..0x1033 - Interrupt level control register."]
    #[inline(always)]
    pub fn int_ctl_iter(self) -> crate::ArrayIter<INT_CTL> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4099), 4, 48) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](int_config::R), [`W`](int_config::W)."]
pub type INT_CONFIG = crate::Reg<int_config::INT_CONFIG_SPEC>;
#[doc = ""]
pub mod int_config;
#[doc = "Read-only, reset value `0`. Fields: [`R`](int_info::R)."]
pub type INT_INFO = crate::Reg<int_info::INT_INFO_SPEC>;
#[doc = ""]
pub mod int_info;
#[doc = "Read-write, reset value `0`. Fields: [`R`](int_thresh::R), [`W`](int_thresh::W)."]
pub type INT_THRESH = crate::Reg<int_thresh::INT_THRESH_SPEC>;
#[doc = ""]
pub mod int_thresh;
#[doc = "Interrupt pending register.\n\nRead-write, reset value `0`. Fields: [`R`](int_ip::R), [`W`](int_ip::W)."]
pub type INT_IP = crate::Reg<int_ip::INT_IP_SPEC>;
#[doc = "Interrupt pending register."]
pub mod int_ip;
#[doc = "Interrupt enable register.\n\nRead-write, reset value `0`. Fields: [`R`](int_ie::R), [`W`](int_ie::W)."]
pub type INT_IE = crate::Reg<int_ie::INT_IE_SPEC>;
#[doc = "Interrupt enable register."]
pub mod int_ie;
#[doc = "Interrupt attribute register.\n\nRead-write, reset value `0`. Fields: [`R`](int_attr::R), [`W`](int_attr::W)."]
pub type INT_ATTR = crate::Reg<int_attr::INT_ATTR_SPEC>;
#[doc = "Interrupt attribute register."]
pub mod int_attr;
#[doc = "Interrupt level control register.\n\nRead-write, reset value `0`. Fields: [`R`](int_ctl::R), [`W`](int_ctl::W)."]
pub type INT_CTL = crate::Reg<int_ctl::INT_CTL_SPEC>;
#[doc = "Interrupt level control register."]
pub mod int_ctl;
