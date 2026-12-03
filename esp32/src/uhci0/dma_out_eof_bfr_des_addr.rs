#[doc = "Register `DMA_OUT_EOF_BFR_DES_ADDR` reader"]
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
    #[doc = "Bits 0:31 - This register stores the address of out link descriptor when there are some errors in this descriptor."]
    #[inline(always)]
    pub fn out_eof_bfr_des_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`DMA_OUT_EOF_BFR_DES_ADDR` register"]
pub struct DMA_OUT_EOF_BFR_DES_ADDR_SPEC;
unsafe impl crate::RegisterSpec for DMA_OUT_EOF_BFR_DES_ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
