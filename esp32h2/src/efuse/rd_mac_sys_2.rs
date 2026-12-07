#[doc = "Register `RD_MAC_SYS_2` reader"]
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
    #[doc = "Bits 0:2 - Stores RF Calibration data. RXIQ version."]
    #[inline(always)]
    pub fn rxiq_version(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:9 - Stores RF Calibration data. RXIQ data 0."]
    #[inline(always)]
    pub fn rxiq_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x7f) as u8)
    }
    #[doc = "Bits 10:16 - Stores RF Calibration data. RXIQ data 1."]
    #[inline(always)]
    pub fn rxiq_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0x7f) as u8)
    }
    #[doc = "Bits 17:21 - Stores the PMU active hp dbias."]
    #[inline(always)]
    pub fn active_hp_dbias(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x1f) as u8)
    }
    #[doc = "Bits 22:26 - Stores the PMU active lp dbias."]
    #[inline(always)]
    pub fn active_lp_dbias(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0x1f) as u8)
    }
    #[doc = "Bits 27:30 - Stores the PMU sleep dbias."]
    #[inline(always)]
    pub fn dslp_dbias(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 0x0f) as u8)
    }
    #[doc = "Bit 31 - Stores the low 1 bit of dbias_vol_gap."]
    #[inline(always)]
    pub fn dbias_vol_gap_value1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
#[doc = "`RD_MAC_SYS_2` register"]
pub struct RD_MAC_SYS_2_SPEC;
unsafe impl crate::RegisterSpec for RD_MAC_SYS_2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
