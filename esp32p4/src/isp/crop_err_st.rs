#[doc = "Register `CROP_ERR_ST` reader"]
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
    #[doc = "Bit 0 - Represents isp_corp row end index over image size"]
    #[inline(always)]
    pub fn crop_y_mismatch(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Represents isp_corp col end index over image size"]
    #[inline(always)]
    pub fn crop_x_mismatch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Represents isp_corp row end index is an even number"]
    #[inline(always)]
    pub fn crop_y_end_even(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Represents isp_corp col end index is an even number"]
    #[inline(always)]
    pub fn crop_x_end_even(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Represents isp_corp row start index is an odd number"]
    #[inline(always)]
    pub fn crop_y_start_odd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Represents isp_corp col start index is an odd number"]
    #[inline(always)]
    pub fn crop_x_start_odd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
#[doc = "`CROP_ERR_ST` register"]
pub struct CROP_ERR_ST_SPEC;
unsafe impl crate::RegisterSpec for CROP_ERR_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
