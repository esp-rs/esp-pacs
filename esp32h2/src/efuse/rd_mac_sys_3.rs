#[doc = "Register `RD_MAC_SYS_3` reader"]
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
    #[doc = "Bits 0:2 - Stores the high 3 bits of dbias_vol_gap."]
    #[inline(always)]
    pub fn dbias_vol_gap_value2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - Stores the sign bit of dbias_vol_gap."]
    #[inline(always)]
    pub fn dbias_vol_gap_sign(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:17 - Reserved."]
    #[inline(always)]
    pub fn mac_reserved_2(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 4) & 0x3fff) as u16)
    }
    #[doc = "Bits 18:20 - Stores the wafer version minor."]
    #[inline(always)]
    pub fn wafer_version_minor(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 7) as u8)
    }
    #[doc = "Bits 21:22 - Stores the wafer version major."]
    #[inline(always)]
    pub fn wafer_version_major(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 3) as u8)
    }
    #[doc = "Bit 23 - Disables check of wafer version major."]
    #[inline(always)]
    pub fn disable_wafer_version_major(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:26 - Stores the flash cap."]
    #[inline(always)]
    pub fn flash_cap(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 7) as u8)
    }
    #[doc = "Bits 27:28 - Stores the flash temp."]
    #[inline(always)]
    pub fn flash_temp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bits 29:31 - Stores the flash vendor."]
    #[inline(always)]
    pub fn flash_vendor(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 7) as u8)
    }
}
#[doc = "`RD_MAC_SYS_3` register"]
pub struct RD_MAC_SYS_3_SPEC;
unsafe impl crate::RegisterSpec for RD_MAC_SYS_3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
