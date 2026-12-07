#[doc = "Register `IN_EOF_DES_ADDR` reader"]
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
    #[doc = "Bits 0:31 - The address of inlink descriptor that produces EOF."]
    #[inline(always)]
    pub fn in_suc_eof_des_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`IN_EOF_DES_ADDR` register"]
pub struct IN_EOF_DES_ADDR_SPEC;
unsafe impl crate::RegisterSpec for IN_EOF_DES_ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
