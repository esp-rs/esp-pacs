#[doc = "Register `CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "This bit is used to select clock for timer %s. When this bit is set to 1 LEDC_APB_CLK_SEL\\[1:0\\] should be 1, otherwise the timer clock may be not accurate. 0: LEDC_PWM_CLK. 1: REF_TICK.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TICK_SEL {
    #[doc = "0: LEDC_PWM_CLK (selected by APB_CLK_SEL)."]
    LedcPwmClk = 0,
    #[doc = "1: REF_TICK."]
    RefTick    = 1,
}
impl From<TICK_SEL> for bool {
    #[inline(always)]
    fn from(variant: TICK_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<TICK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TICK_SEL {
        match self.bits {
            false => TICK_SEL::LedcPwmClk,
            true => TICK_SEL::RefTick,
        }
    }
    #[doc = "LEDC_PWM_CLK (selected by APB_CLK_SEL)."]
    #[inline(always)]
    pub fn is_ledc_pwm_clk(&self) -> bool {
        *self == TICK_SEL::LedcPwmClk
    }
    #[doc = "REF_TICK."]
    #[inline(always)]
    pub fn is_ref_tick(&self) -> bool {
        *self == TICK_SEL::RefTick
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, TICK_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "LEDC_PWM_CLK (selected by APB_CLK_SEL)."]
    #[inline(always)]
    pub fn ledc_pwm_clk(self) -> &'a mut REG::W {
        self.variant(TICK_SEL::LedcPwmClk)
    }
    #[doc = "REF_TICK."]
    #[inline(always)]
    pub fn ref_tick(self) -> &'a mut REG::W {
        self.variant(TICK_SEL::RefTick)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:3 - This register is used to control the range of the counter in timer %s."]
    #[inline(always)]
    pub fn duty_res(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:21 - This register is used to configure the divisor for the divider in timer %s. The least significant eight bits represent the fractional part."]
    #[inline(always)]
    pub fn clk_div(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 4) & 0x0003_ffff)
    }
    #[doc = "Bit 22 - This bit is used to suspend the counter in timer %s."]
    #[inline(always)]
    pub fn pause(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - This bit is used to reset timer %s. The counter will show 0 after reset."]
    #[inline(always)]
    pub fn rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - This bit is used to select clock for timer %s. When this bit is set to 1 LEDC_APB_CLK_SEL\\[1:0\\] should be 1, otherwise the timer clock may be not accurate. 0: LEDC_PWM_CLK. 1: REF_TICK."]
    #[inline(always)]
    pub fn tick_sel(&self) -> crate::BitReader<TICK_SEL> {
        <crate::BitReader<TICK_SEL>>::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - This register is used to control the range of the counter in timer %s."]
    #[inline(always)]
    pub fn duty_res(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 4> {
        <crate::FieldWriter<'_, CONF_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:21 - This register is used to configure the divisor for the divider in timer %s. The least significant eight bits represent the fractional part."]
    #[inline(always)]
    pub fn clk_div(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 18, u32> {
        <crate::FieldWriter<'_, CONF_SPEC, 18, u32>>::new(self, 4)
    }
    #[doc = "Bit 22 - This bit is used to suspend the counter in timer %s."]
    #[inline(always)]
    pub fn pause(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - This bit is used to reset timer %s. The counter will show 0 after reset."]
    #[inline(always)]
    pub fn rst(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - This bit is used to select clock for timer %s. When this bit is set to 1 LEDC_APB_CLK_SEL\\[1:0\\] should be 1, otherwise the timer clock may be not accurate. 0: LEDC_PWM_CLK. 1: REF_TICK."]
    #[inline(always)]
    pub fn tick_sel(&mut self) -> crate::BitWriter<'_, CONF_SPEC, TICK_SEL> {
        <crate::BitWriter<'_, CONF_SPEC, TICK_SEL>>::new(self, 24)
    }
    #[doc = "Bit 25 - Set this bit to update LEDC_CLK_DIV_TIMER%s and LEDC_TIMER%s_DUTY_RES."]
    #[inline(always)]
    pub fn para_up(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 25)
    }
}
#[doc = "`CONF` register"]
pub struct CONF_SPEC;
unsafe impl crate::RegisterSpec for CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0080_0000;
}
