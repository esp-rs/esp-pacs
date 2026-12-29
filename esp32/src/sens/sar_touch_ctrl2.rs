#[doc = "Register `SAR_TOUCH_CTRL2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_TOUCH_CTRL2` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "1: to start touch fsm by SW 0: to start touch fsm by timer\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TOUCH_START_FORCE {
    #[doc = "0: Start touch FSM via timer."]
    Timer    = 0,
    #[doc = "1: Start touch FSM via software."]
    Software = 1,
}
impl From<TOUCH_START_FORCE> for bool {
    #[inline(always)]
    fn from(variant: TOUCH_START_FORCE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<TOUCH_START_FORCE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TOUCH_START_FORCE {
        match self.bits {
            false => TOUCH_START_FORCE::Timer,
            true => TOUCH_START_FORCE::Software,
        }
    }
    #[doc = "Start touch FSM via timer."]
    #[inline(always)]
    pub fn is_timer(&self) -> bool {
        *self == TOUCH_START_FORCE::Timer
    }
    #[doc = "Start touch FSM via software."]
    #[inline(always)]
    pub fn is_software(&self) -> bool {
        *self == TOUCH_START_FORCE::Software
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, TOUCH_START_FORCE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Start touch FSM via timer."]
    #[inline(always)]
    pub fn timer(self) -> &'a mut REG::W {
        self.variant(TOUCH_START_FORCE::Timer)
    }
    #[doc = "Start touch FSM via software."]
    #[inline(always)]
    pub fn software(self) -> &'a mut REG::W {
        self.variant(TOUCH_START_FORCE::Software)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:9 - 10-bit register to indicate which pads are \"touched\""]
    #[inline(always)]
    pub fn touch_meas_en(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bit 10 - fsm set 1 to indicate touch touch meas is done"]
    #[inline(always)]
    pub fn touch_meas_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - 1: TOUCH_START & TOUCH_XPD is controlled by touch fsm 0: TOUCH_START & TOUCH_XPD is controlled by registers"]
    #[inline(always)]
    pub fn touch_start_fsm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - 1: start touch fsm valid when reg_touch_start_force is set"]
    #[inline(always)]
    pub fn touch_start_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - 1: to start touch fsm by SW 0: to start touch fsm by timer"]
    #[inline(always)]
    pub fn touch_start_force(&self) -> crate::BitReader<TOUCH_START_FORCE> {
        <crate::BitReader<TOUCH_START_FORCE>>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:29 - sleep cycles for timer"]
    #[inline(always)]
    pub fn touch_sleep_cycles(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 14) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 11 - 1: TOUCH_START & TOUCH_XPD is controlled by touch fsm 0: TOUCH_START & TOUCH_XPD is controlled by registers"]
    #[inline(always)]
    pub fn touch_start_fsm_en(&mut self) -> crate::BitWriter<'_, SAR_TOUCH_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_TOUCH_CTRL2_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - 1: start touch fsm valid when reg_touch_start_force is set"]
    #[inline(always)]
    pub fn touch_start_en(&mut self) -> crate::BitWriter<'_, SAR_TOUCH_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_TOUCH_CTRL2_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - 1: to start touch fsm by SW 0: to start touch fsm by timer"]
    #[inline(always)]
    pub fn touch_start_force(
        &mut self,
    ) -> crate::BitWriter<'_, SAR_TOUCH_CTRL2_SPEC, TOUCH_START_FORCE> {
        <crate::BitWriter<'_, SAR_TOUCH_CTRL2_SPEC, TOUCH_START_FORCE>>::new(self, 13)
    }
    #[doc = "Bits 14:29 - sleep cycles for timer"]
    #[inline(always)]
    pub fn touch_sleep_cycles(&mut self) -> crate::FieldWriter<'_, SAR_TOUCH_CTRL2_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SAR_TOUCH_CTRL2_SPEC, 16, u16>>::new(self, 14)
    }
    #[doc = "Bit 30 - to clear reg_touch_meas_en"]
    #[inline(always)]
    pub fn touch_meas_en_clr(&mut self) -> crate::BitWriter<'_, SAR_TOUCH_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_TOUCH_CTRL2_SPEC>>::new(self, 30)
    }
}
#[doc = "`SAR_TOUCH_CTRL2` register"]
pub struct SAR_TOUCH_CTRL2_SPEC;
unsafe impl crate::RegisterSpec for SAR_TOUCH_CTRL2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0040_0800;
}
