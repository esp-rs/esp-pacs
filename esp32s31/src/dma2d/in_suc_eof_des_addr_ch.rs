#[doc = "Register `IN_SUC_EOF_DES_ADDR_CH%s` reader"]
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
    #[doc = "Bits 0:31 - This register stores the address of the inlink descriptor when the EOF bit in this descriptor is 1."]
    #[inline(always)]
    pub fn in_suc_eof_des_addr_ch(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`IN_SUC_EOF_DES_ADDR_CH%s` register"]
pub struct IN_SUC_EOF_DES_ADDR_CH_SPEC;
unsafe impl crate::RegisterSpec for IN_SUC_EOF_DES_ADDR_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
