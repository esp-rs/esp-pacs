#[doc = "Register `NEGPULSE` reader"]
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
    #[doc = "Bits 0:11 - Represents the minimal input clock counter value between two negative edges. It is used for baud rate detection."]
    #[inline(always)]
    pub fn negedge_min_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
}
#[doc = "`NEGPULSE` register"]
pub struct NEGPULSE_SPEC;
unsafe impl crate::RegisterSpec for NEGPULSE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x0fff;
}
