#[doc = "Register `LP_INT_ST` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 30 - Status of RTC main timer overflow interrupt ."]
    #[inline(always)]
    pub fn main_timer_overflow(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Status of RTC main timer interrupt ."]
    #[inline(always)]
    pub fn main_timer(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
#[doc = "`LP_INT_ST` register"]
pub struct LP_INT_ST_SPEC;
unsafe impl crate::RegisterSpec for LP_INT_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
