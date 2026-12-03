#[doc = "Register `CONF_STATUS` reader"]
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
    #[doc = "Bits 0:7 - func0 config0 (addr: 0x20f0 ) status"]
    #[inline(always)]
    pub fn func0_config0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - sdr25 status"]
    #[inline(always)]
    pub fn sdr25_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - sdr50 status"]
    #[inline(always)]
    pub fn sdr50_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - sdr104 status"]
    #[inline(always)]
    pub fn sdr104_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - ddr50 status"]
    #[inline(always)]
    pub fn ddr50_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:14 - tune_st fsm status"]
    #[inline(always)]
    pub fn tune_st(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bit 15 - sdio switch voltage status:0-3.3V, 1-1.8V."]
    #[inline(always)]
    pub fn sdio_switch_volt_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - sdio switch voltage ldo ready"]
    #[inline(always)]
    pub fn sdio_switch_end(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
}
#[doc = "`CONF_STATUS` register"]
pub struct CONF_STATUS_SPEC;
unsafe impl crate::RegisterSpec for CONF_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
