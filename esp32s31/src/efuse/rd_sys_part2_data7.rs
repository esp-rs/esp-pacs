#[doc = "Register `RD_SYS_PART2_DATA7` reader"]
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
    #[doc = "Bits 0:15 - Power glitch monitor threthold."]
    #[inline(always)]
    pub fn pvt_0_limit(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Power glitch monitor threthold."]
    #[inline(always)]
    pub fn pvt_1_limit(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "`RD_SYS_PART2_DATA7` register"]
pub struct RD_SYS_PART2_DATA7_SPEC;
unsafe impl crate::RegisterSpec for RD_SYS_PART2_DATA7_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
