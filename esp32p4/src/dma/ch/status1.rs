#[doc = "Register `STATUS1` reader"]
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
    #[doc = "Bits 0:14 - NA"]
    #[inline(always)]
    pub fn ch1_data_left_in_fifo(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x7fff) as u16)
    }
}
#[doc = "`STATUS1` register"]
pub struct STATUS1_SPEC;
unsafe impl crate::RegisterSpec for STATUS1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
