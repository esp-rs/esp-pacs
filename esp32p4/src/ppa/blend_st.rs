#[doc = "Register `BLEND_ST` reader"]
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
    #[doc = "Bit 0 - 1: indicate the size of two image is different."]
    #[inline(always)]
    pub fn blend_size_diff_st(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Represents that x param is an odd num when enable yuv422 or yuv420"]
    #[inline(always)]
    pub fn blend_yuv_x_scale_err_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Represents that y param is an odd num when enable yuv420"]
    #[inline(always)]
    pub fn blend_yuv_y_scale_err_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
#[doc = "`BLEND_ST` register"]
pub struct BLEND_ST_SPEC;
unsafe impl crate::RegisterSpec for BLEND_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
