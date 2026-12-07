#[doc = "Register `PRO_DCACHE_DBUG9` reader"]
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
    pub fn pro_opsdramaddr_ia(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x000f_ffff)
    }
}
#[doc = "`PRO_DCACHE_DBUG9` register"]
pub struct PRO_DCACHE_DBUG9_SPEC;
unsafe impl crate::RegisterSpec for PRO_DCACHE_DBUG9_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
