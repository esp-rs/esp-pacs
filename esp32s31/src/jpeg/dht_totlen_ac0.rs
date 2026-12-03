#[doc = "Register `DHT_TOTLEN_AC0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - write the numbers of 1~n codeword length sum from 1~16 of ac0 table"]
    #[inline(always)]
    pub fn dht_totlen_ac0(&mut self) -> crate::FieldWriter<'_, DHT_TOTLEN_AC0_SPEC, 32, u32> {
        <crate::FieldWriter<'_, DHT_TOTLEN_AC0_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`DHT_TOTLEN_AC0` register"]
pub struct DHT_TOTLEN_AC0_SPEC;
unsafe impl crate::RegisterSpec for DHT_TOTLEN_AC0_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
