#[doc = "Register `SAR_TSENS_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_TSENS_CTRL` writer"]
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
    #[doc = "Bits 0:7 - temperature sensor data out"]
    #[inline(always)]
    pub fn sar_tsens_out(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - indicate temperature sensor out ready"]
    #[inline(always)]
    pub fn sar_tsens_ready(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 12 - enable temperature sensor to send out interrupt"]
    #[inline(always)]
    pub fn sar_tsens_int_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - invert temperature sensor data"]
    #[inline(always)]
    pub fn sar_tsens_in_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:21 - temperature sensor clock divider"]
    #[inline(always)]
    pub fn sar_tsens_clk_div(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0xff) as u8)
    }
    #[doc = "Bit 22 - temperature sensor power up"]
    #[inline(always)]
    pub fn sar_tsens_power_up(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - 1: dump out & power up controlled by SW 0: by FSM"]
    #[inline(always)]
    pub fn sar_tsens_power_up_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - temperature sensor dump out only active when reg_tsens_power_up_force = 1"]
    #[inline(always)]
    pub fn sar_tsens_dump_out(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 12 - enable temperature sensor to send out interrupt"]
    #[inline(always)]
    pub fn sar_tsens_int_en(&mut self) -> crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC> {
        <crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - invert temperature sensor data"]
    #[inline(always)]
    pub fn sar_tsens_in_inv(&mut self) -> crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC> {
        <crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC>>::new(self, 13)
    }
    #[doc = "Bits 14:21 - temperature sensor clock divider"]
    #[inline(always)]
    pub fn sar_tsens_clk_div(&mut self) -> crate::FieldWriter<'_, SAR_TSENS_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, SAR_TSENS_CTRL_SPEC, 8>>::new(self, 14)
    }
    #[doc = "Bit 22 - temperature sensor power up"]
    #[inline(always)]
    pub fn sar_tsens_power_up(&mut self) -> crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC> {
        <crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - 1: dump out & power up controlled by SW 0: by FSM"]
    #[inline(always)]
    pub fn sar_tsens_power_up_force(&mut self) -> crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC> {
        <crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - temperature sensor dump out only active when reg_tsens_power_up_force = 1"]
    #[inline(always)]
    pub fn sar_tsens_dump_out(&mut self) -> crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC> {
        <crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC>>::new(self, 24)
    }
}
#[doc = "`SAR_TSENS_CTRL` register"]
pub struct SAR_TSENS_CTRL_SPEC;
unsafe impl crate::RegisterSpec for SAR_TSENS_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0001_9000;
}
