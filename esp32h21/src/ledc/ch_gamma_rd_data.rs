#[doc = "Register `CH%s_GAMMA_RD_DATA` reader"]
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
    #[doc = "Bits 0:30 - Ledc ch%s gamma ram read data."]
    #[inline(always)]
    pub fn ch_gamma_rd_data(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x7fff_ffff)
    }
}
#[doc = "`CH%s_GAMMA_RD_DATA` register"]
pub struct CH_GAMMA_RD_DATA_SPEC;
unsafe impl crate::RegisterSpec for CH_GAMMA_RD_DATA_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
