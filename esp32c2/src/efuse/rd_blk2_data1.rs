#[doc = "Register `RD_BLK2_DATA1` reader"]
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
    #[doc = "Bits 0:15 - Store the bit \\[31:47\\] of MAC."]
    #[inline(always)]
    pub fn mac_id_high(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:18 - Store wafer version."]
    #[inline(always)]
    pub fn wafer_version(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bits 19:21 - Store package version."]
    #[inline(always)]
    pub fn pkg_version(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 7) as u8)
    }
    #[doc = "Bits 22:24 - Store efuse version."]
    #[inline(always)]
    pub fn blk2_efuse_version(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 7) as u8)
    }
    #[doc = "Bits 25:28 - Store rf configuration parameters."]
    #[inline(always)]
    pub fn rf_ref_i_bias_config(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 0x0f) as u8)
    }
    #[doc = "Bits 29:31 - Store the bit \\[0:2\\] of ido configuration parameters."]
    #[inline(always)]
    pub fn ldo_vol_bias_config_low(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 7) as u8)
    }
}
#[doc = "`RD_BLK2_DATA1` register"]
pub struct RD_BLK2_DATA1_SPEC;
unsafe impl crate::RegisterSpec for RD_BLK2_DATA1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
