#[doc = "Register `PRO_CACHE_4` reader"]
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
    #[doc = "Bits 0:16 - Record the illegitimate information of Dcache to access memory. \\[16\\]: access enable, active low. \\[15:4\\]: store the bits \\[11:0\\] of address. \\[3:0\\]: Dcache bus write byte enables, active low."]
    #[inline(always)]
    pub fn pro_cache_ilg_st_d(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0001_ffff)
    }
}
#[doc = "`PRO_CACHE_4` register"]
pub struct PRO_CACHE_4_SPEC;
unsafe impl crate::RegisterSpec for PRO_CACHE_4_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
