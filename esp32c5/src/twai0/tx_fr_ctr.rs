#[doc = "Register `TX_FR_CTR` reader"]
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
    #[doc = "Bits 0:31 - Number of transmitted frames by CTU CAN FD."]
    #[inline(always)]
    pub fn tx_ctr_val(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`TX_FR_CTR` register"]
pub struct TX_FR_CTR_SPEC;
unsafe impl crate::RegisterSpec for TX_FR_CTR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
