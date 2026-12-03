#[doc = "Register `RD_WR_DIS` reader"]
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
    #[doc = "Bits 0:31 - Represents whether programming of individual eFuse memory bit is disabled. For mapping between the bits of this field and the eFuse memory bits, please refer to Table \\ref{tab:efuse-block0-para} and Table \\ref{tab:efuse-block-1-10-para}.\\\\1: Disabled\\\\0: Enabled\\\\"]
    #[inline(always)]
    pub fn wr_dis(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`RD_WR_DIS` register"]
pub struct RD_WR_DIS_SPEC;
unsafe impl crate::RegisterSpec for RD_WR_DIS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
