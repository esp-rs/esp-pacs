#[doc = "Register `RTC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RTC` writer"]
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
    #[doc = "Bit 7 - enable dig regulator cali"]
    #[inline(always)]
    pub fn dig_reg_cal_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 14:21 - SCK_DCAP"]
    #[inline(always)]
    pub fn sck_dcap(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0xff) as u8)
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
    pub fn regulator_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - RTC_REG force power on (for RTC_REG power down means decrease the voltage to 0.8v or lower )"]
    #[inline(always)]
    pub fn regulator_force_pu(&self) -> crate::BitReader {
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
    #[doc = "Bit 7 - enable dig regulator cali"]
    #[inline(always)]
    pub fn dig_reg_cal_en(&mut self) -> crate::BitWriter<'_, RTC_SPEC> {
        <crate::BitWriter<'_, RTC_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 14:21 - SCK_DCAP"]
    #[inline(always)]
    pub fn sck_dcap(&mut self) -> crate::FieldWriter<'_, RTC_SPEC, 8> {
        <crate::FieldWriter<'_, RTC_SPEC, 8>>::new(self, 14)
    }
    #[doc = "Bit 28 - RTC_DBOOST force power down"]
    #[inline(always)]
    pub fn dboost_force_pd(&mut self) -> crate::BitWriter<'_, RTC_SPEC> {
        <crate::BitWriter<'_, RTC_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - RTC_DBOOST force power up"]
    #[inline(always)]
    pub fn dboost_force_pu(&mut self) -> crate::BitWriter<'_, RTC_SPEC> {
        <crate::BitWriter<'_, RTC_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - RTC_REG force power down (for RTC_REG power down means decrease the voltage to 0.8v or lower )"]
    #[inline(always)]
    pub fn regulator_force_pd(&mut self) -> crate::BitWriter<'_, RTC_SPEC> {
        <crate::BitWriter<'_, RTC_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - RTC_REG force power on (for RTC_REG power down means decrease the voltage to 0.8v or lower )"]
    #[inline(always)]
    pub fn regulator_force_pu(&mut self) -> crate::BitWriter<'_, RTC_SPEC> {
        <crate::BitWriter<'_, RTC_SPEC>>::new(self, 31)
    }
}
#[doc = "`RTC` register"]
pub struct RTC_SPEC;
unsafe impl crate::RegisterSpec for RTC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xa000_0000;
}
