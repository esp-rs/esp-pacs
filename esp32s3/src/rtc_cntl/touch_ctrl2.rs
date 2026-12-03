#[doc = "Register `TOUCH_CTRL2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_CTRL2` writer"]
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
    #[doc = "Bits 2:3 - TOUCH_DRANGE"]
    #[inline(always)]
    pub fn touch_drange(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - TOUCH_DREFL"]
    #[inline(always)]
    pub fn touch_drefl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - TOUCH_DREFH"]
    #[inline(always)]
    pub fn touch_drefh(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bit 8 - TOUCH_XPD_BIAS"]
    #[inline(always)]
    pub fn touch_xpd_bias(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:11 - TOUCH pad0 reference cap"]
    #[inline(always)]
    pub fn touch_refc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 7) as u8)
    }
    #[doc = "Bit 12 - 1:use self bias 0:use bandgap bias"]
    #[inline(always)]
    pub fn touch_dbias(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - touch timer enable bit"]
    #[inline(always)]
    pub fn touch_slp_timer_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - 1: TOUCH_START & TOUCH_XPD is controlled by touch fsm"]
    #[inline(always)]
    pub fn touch_start_fsm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - 1: start touch fsm"]
    #[inline(always)]
    pub fn touch_start_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - 1: to start touch fsm by SW"]
    #[inline(always)]
    pub fn touch_start_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:24 - the waiting cycles (in 8MHz) between TOUCH_START and TOUCH_XPD"]
    #[inline(always)]
    pub fn touch_xpd_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0xff) as u8)
    }
    #[doc = "Bits 25:26 - when a touch pad is active sleep cycle could be divided by this number"]
    #[inline(always)]
    pub fn touch_slp_cyc_div(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 3) as u8)
    }
    #[doc = "Bits 27:28 - force touch timer done"]
    #[inline(always)]
    pub fn touch_timer_force_done(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bit 29 - reset upgrade touch"]
    #[inline(always)]
    pub fn touch_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - touch clock force on"]
    #[inline(always)]
    pub fn touch_clk_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - touch clock enable"]
    #[inline(always)]
    pub fn touch_clkgate_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 2:3 - TOUCH_DRANGE"]
    #[inline(always)]
    pub fn touch_drange(&mut self) -> crate::FieldWriter<'_, TOUCH_CTRL2_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_CTRL2_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - TOUCH_DREFL"]
    #[inline(always)]
    pub fn touch_drefl(&mut self) -> crate::FieldWriter<'_, TOUCH_CTRL2_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_CTRL2_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - TOUCH_DREFH"]
    #[inline(always)]
    pub fn touch_drefh(&mut self) -> crate::FieldWriter<'_, TOUCH_CTRL2_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_CTRL2_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bit 8 - TOUCH_XPD_BIAS"]
    #[inline(always)]
    pub fn touch_xpd_bias(&mut self) -> crate::BitWriter<'_, TOUCH_CTRL2_SPEC> {
        <crate::BitWriter<'_, TOUCH_CTRL2_SPEC>>::new(self, 8)
    }
    #[doc = "Bits 9:11 - TOUCH pad0 reference cap"]
    #[inline(always)]
    pub fn touch_refc(&mut self) -> crate::FieldWriter<'_, TOUCH_CTRL2_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_CTRL2_SPEC, 3>>::new(self, 9)
    }
    #[doc = "Bit 12 - 1:use self bias 0:use bandgap bias"]
    #[inline(always)]
    pub fn touch_dbias(&mut self) -> crate::BitWriter<'_, TOUCH_CTRL2_SPEC> {
        <crate::BitWriter<'_, TOUCH_CTRL2_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - touch timer enable bit"]
    #[inline(always)]
    pub fn touch_slp_timer_en(&mut self) -> crate::BitWriter<'_, TOUCH_CTRL2_SPEC> {
        <crate::BitWriter<'_, TOUCH_CTRL2_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - 1: TOUCH_START & TOUCH_XPD is controlled by touch fsm"]
    #[inline(always)]
    pub fn touch_start_fsm_en(&mut self) -> crate::BitWriter<'_, TOUCH_CTRL2_SPEC> {
        <crate::BitWriter<'_, TOUCH_CTRL2_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - 1: start touch fsm"]
    #[inline(always)]
    pub fn touch_start_en(&mut self) -> crate::BitWriter<'_, TOUCH_CTRL2_SPEC> {
        <crate::BitWriter<'_, TOUCH_CTRL2_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - 1: to start touch fsm by SW"]
    #[inline(always)]
    pub fn touch_start_force(&mut self) -> crate::BitWriter<'_, TOUCH_CTRL2_SPEC> {
        <crate::BitWriter<'_, TOUCH_CTRL2_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:24 - the waiting cycles (in 8MHz) between TOUCH_START and TOUCH_XPD"]
    #[inline(always)]
    pub fn touch_xpd_wait(&mut self) -> crate::FieldWriter<'_, TOUCH_CTRL2_SPEC, 8> {
        <crate::FieldWriter<'_, TOUCH_CTRL2_SPEC, 8>>::new(self, 17)
    }
    #[doc = "Bits 25:26 - when a touch pad is active sleep cycle could be divided by this number"]
    #[inline(always)]
    pub fn touch_slp_cyc_div(&mut self) -> crate::FieldWriter<'_, TOUCH_CTRL2_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_CTRL2_SPEC, 2>>::new(self, 25)
    }
    #[doc = "Bits 27:28 - force touch timer done"]
    #[inline(always)]
    pub fn touch_timer_force_done(&mut self) -> crate::FieldWriter<'_, TOUCH_CTRL2_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_CTRL2_SPEC, 2>>::new(self, 27)
    }
    #[doc = "Bit 29 - reset upgrade touch"]
    #[inline(always)]
    pub fn touch_reset(&mut self) -> crate::BitWriter<'_, TOUCH_CTRL2_SPEC> {
        <crate::BitWriter<'_, TOUCH_CTRL2_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - touch clock force on"]
    #[inline(always)]
    pub fn touch_clk_fo(&mut self) -> crate::BitWriter<'_, TOUCH_CTRL2_SPEC> {
        <crate::BitWriter<'_, TOUCH_CTRL2_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - touch clock enable"]
    #[inline(always)]
    pub fn touch_clkgate_en(&mut self) -> crate::BitWriter<'_, TOUCH_CTRL2_SPEC> {
        <crate::BitWriter<'_, TOUCH_CTRL2_SPEC>>::new(self, 31)
    }
}
#[doc = "`TOUCH_CTRL2` register"]
pub struct TOUCH_CTRL2_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_CTRL2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0008_40cc;
}
