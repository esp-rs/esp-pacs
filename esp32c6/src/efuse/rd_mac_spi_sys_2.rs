#[doc = "Register `RD_MAC_SPI_SYS_2` reader"]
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
    #[doc = "Bits 0:4 - Stores the active hp dbias."]
    #[inline(always)]
    pub fn active_hp_dbias(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:9 - Stores the active lp dbias."]
    #[inline(always)]
    pub fn active_lp_dbias(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x1f) as u8)
    }
    #[doc = "Bits 10:11 - Stores the lslp hp dbg."]
    #[inline(always)]
    pub fn lslp_hp_dbg(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:15 - Stores the lslp hp dbias."]
    #[inline(always)]
    pub fn lslp_hp_dbias(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:18 - Stores the dslp lp dbg."]
    #[inline(always)]
    pub fn dslp_lp_dbg(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bits 19:22 - Stores the dslp lp dbias."]
    #[inline(always)]
    pub fn dslp_lp_dbias(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0x0f) as u8)
    }
    #[doc = "Bits 23:27 - Stores the hp and lp dbias vol gap."]
    #[inline(always)]
    pub fn dbias_vol_gap(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0x1f) as u8)
    }
    #[doc = "Bits 28:31 - Reserved."]
    #[inline(always)]
    pub fn spi_pad_conf_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
#[doc = "`RD_MAC_SPI_SYS_2` register"]
pub struct RD_MAC_SPI_SYS_2_SPEC;
unsafe impl crate::RegisterSpec for RD_MAC_SPI_SYS_2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
