#[doc = "Register `DHT_VAl_DC0` writer"]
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
    #[doc = "Bits 0:31 - write codeword corresponding huffman values of dc0 table"]
    #[inline(always)]
    pub fn dht_val_dc0(&mut self) -> crate::FieldWriter<'_, DHT_VAL_DC0_SPEC, 32, u32> {
        <crate::FieldWriter<'_, DHT_VAL_DC0_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`DHT_VAl_DC0` register"]
pub struct DHT_VAL_DC0_SPEC;
unsafe impl crate::RegisterSpec for DHT_VAL_DC0_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
