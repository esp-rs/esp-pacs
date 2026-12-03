#[doc = "Register `APP_DCACHE_DBUG5` reader"]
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
    #[doc = "Bits 0:19"]
    #[inline(always)]
    pub fn app_drom0addr0_ia(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x000f_ffff)
    }
}
#[doc = "`APP_DCACHE_DBUG5` register"]
pub struct APP_DCACHE_DBUG5_SPEC;
unsafe impl crate::RegisterSpec for APP_DCACHE_DBUG5_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
