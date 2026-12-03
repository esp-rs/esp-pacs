#[doc = "Register `APP_DCACHE_DBUG1` reader"]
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
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn app_ctag_ram_rdata(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`APP_DCACHE_DBUG1` register"]
pub struct APP_DCACHE_DBUG1_SPEC;
unsafe impl crate::RegisterSpec for APP_DCACHE_DBUG1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
