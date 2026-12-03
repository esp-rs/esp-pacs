#[doc = "Register `REG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REG` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 7 - N/A"]
    #[inline(always)]
    pub fn sck_dcap_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:10 - DIG_REG_DBIAS during sleep"]
    #[inline(always)]
    pub fn dig_dbias_slp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 11:13 - DIG_REG_DBIAS during wakeup"]
    #[inline(always)]
    pub fn dig_dbias_wak(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 7) as u8)
    }
    #[doc = "Bits 14:21 - SCK_DCAP"]
    #[inline(always)]
    pub fn sck_dcap(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0xff) as u8)
    }
    #[doc = "Bits 22:24 - RTC_DBIAS during sleep"]
    #[inline(always)]
    pub fn dbias_slp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 7) as u8)
    }
    #[doc = "Bits 25:27 - RTC_DBIAS during wakeup"]
    #[inline(always)]
    pub fn dbias_wak(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 7) as u8)
    }
    #[doc = "Bit 28 - RTC_DBOOST force power down"]
    #[inline(always)]
    pub fn dboost_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - RTC_DBOOST force power up"]
    #[inline(always)]
    pub fn dboost_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - RTC_REG force power down (for RTC_REG power down means decrease the voltage to 0.8v or lower )"]
    #[inline(always)]
    pub fn force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - RTC_REG force power up"]
    #[inline(always)]
    pub fn force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 7 - N/A"]
    #[inline(always)]
    pub fn sck_dcap_force(&mut self) -> crate::BitWriter<'_, REG_SPEC> {
        <crate::BitWriter<'_, REG_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:10 - DIG_REG_DBIAS during sleep"]
    #[inline(always)]
    pub fn dig_dbias_slp(&mut self) -> crate::FieldWriter<'_, REG_SPEC, 3> {
        <crate::FieldWriter<'_, REG_SPEC, 3>>::new(self, 8)
    }
    #[doc = "Bits 11:13 - DIG_REG_DBIAS during wakeup"]
    #[inline(always)]
    pub fn dig_dbias_wak(&mut self) -> crate::FieldWriter<'_, REG_SPEC, 3> {
        <crate::FieldWriter<'_, REG_SPEC, 3>>::new(self, 11)
    }
    #[doc = "Bits 14:21 - SCK_DCAP"]
    #[inline(always)]
    pub fn sck_dcap(&mut self) -> crate::FieldWriter<'_, REG_SPEC, 8> {
        <crate::FieldWriter<'_, REG_SPEC, 8>>::new(self, 14)
    }
    #[doc = "Bits 22:24 - RTC_DBIAS during sleep"]
    #[inline(always)]
    pub fn dbias_slp(&mut self) -> crate::FieldWriter<'_, REG_SPEC, 3> {
        <crate::FieldWriter<'_, REG_SPEC, 3>>::new(self, 22)
    }
    #[doc = "Bits 25:27 - RTC_DBIAS during wakeup"]
    #[inline(always)]
    pub fn dbias_wak(&mut self) -> crate::FieldWriter<'_, REG_SPEC, 3> {
        <crate::FieldWriter<'_, REG_SPEC, 3>>::new(self, 25)
    }
    #[doc = "Bit 28 - RTC_DBOOST force power down"]
    #[inline(always)]
    pub fn dboost_force_pd(&mut self) -> crate::BitWriter<'_, REG_SPEC> {
        <crate::BitWriter<'_, REG_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - RTC_DBOOST force power up"]
    #[inline(always)]
    pub fn dboost_force_pu(&mut self) -> crate::BitWriter<'_, REG_SPEC> {
        <crate::BitWriter<'_, REG_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - RTC_REG force power down (for RTC_REG power down means decrease the voltage to 0.8v or lower )"]
    #[inline(always)]
    pub fn force_pd(&mut self) -> crate::BitWriter<'_, REG_SPEC> {
        <crate::BitWriter<'_, REG_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - RTC_REG force power up"]
    #[inline(always)]
    pub fn force_pu(&mut self) -> crate::BitWriter<'_, REG_SPEC> {
        <crate::BitWriter<'_, REG_SPEC>>::new(self, 31)
    }
}
#[doc = "`REG` register"]
pub struct REG_SPEC;
unsafe impl crate::RegisterSpec for REG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2900_2400;
}
