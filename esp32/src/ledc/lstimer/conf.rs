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
#[doc = "This bit is used to choose slow_clk or ref_tick for low speed timer0. 1'b1:slow_clk 0:ref_tick\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TICK_SEL {
    #[doc = "0: REF_TICK."]
    RefTick = 0,
    #[doc = "1: Slow clock selected by LEDC_APB_CLK_SEL."]
    SlowClk = 1,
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
            false => TICK_SEL::RefTick,
            true => TICK_SEL::SlowClk,
        }
    }
    #[doc = "REF_TICK."]
    #[inline(always)]
    pub fn is_ref_tick(&self) -> bool {
        *self == TICK_SEL::RefTick
    }
    #[doc = "Slow clock selected by LEDC_APB_CLK_SEL."]
    #[inline(always)]
    pub fn is_slow_clk(&self) -> bool {
        *self == TICK_SEL::SlowClk
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, TICK_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "REF_TICK."]
    #[inline(always)]
    pub fn ref_tick(self) -> &'a mut REG::W {
        self.variant(TICK_SEL::RefTick)
    }
    #[doc = "Slow clock selected by LEDC_APB_CLK_SEL."]
    #[inline(always)]
    pub fn slow_clk(self) -> &'a mut REG::W {
        self.variant(TICK_SEL::SlowClk)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:4 - This register controls the range of the counter in low speed timer0. the counter range is \\[0 2**reg_lstimer0_lim\\] the max bit width for counter is 20."]
    #[inline(always)]
    pub fn duty_res(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:22 - This register is used to configure parameter for divider in low speed timer0 the least significant eight bits represent the decimal part."]
    #[inline(always)]
    pub fn div_num(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 5) & 0x0003_ffff)
    }
    #[doc = "Bit 23 - This bit is used to pause the counter in low speed timer0."]
    #[inline(always)]
    pub fn pause(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - This bit is used to reset low speed timer0 the counter will be 0 after reset."]
    #[inline(always)]
    pub fn rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - This bit is used to choose slow_clk or ref_tick for low speed timer0. 1'b1:slow_clk 0:ref_tick"]
    #[inline(always)]
    pub fn tick_sel(&self) -> crate::BitReader<TICK_SEL> {
        <crate::BitReader<TICK_SEL>>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Set this bit to update reg_div_num_lstime0 and reg_lstimer0_lim."]
    #[inline(always)]
    pub fn para_up(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4 - This register controls the range of the counter in low speed timer0. the counter range is \\[0 2**reg_lstimer0_lim\\] the max bit width for counter is 20."]
    #[inline(always)]
    pub fn duty_res(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 5> {
        <crate::FieldWriter<'_, CONF_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bits 5:22 - This register is used to configure parameter for divider in low speed timer0 the least significant eight bits represent the decimal part."]
    #[inline(always)]
    pub fn div_num(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 18, u32> {
        <crate::FieldWriter<'_, CONF_SPEC, 18, u32>>::new(self, 5)
    }
    #[doc = "Bit 23 - This bit is used to pause the counter in low speed timer0."]
    #[inline(always)]
    pub fn pause(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - This bit is used to reset low speed timer0 the counter will be 0 after reset."]
    #[inline(always)]
    pub fn rst(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - This bit is used to choose slow_clk or ref_tick for low speed timer0. 1'b1:slow_clk 0:ref_tick"]
    #[inline(always)]
    pub fn tick_sel(&mut self) -> crate::BitWriter<'_, CONF_SPEC, TICK_SEL> {
        <crate::BitWriter<'_, CONF_SPEC, TICK_SEL>>::new(self, 25)
    }
    #[doc = "Bit 26 - Set this bit to update reg_div_num_lstime0 and reg_lstimer0_lim."]
    #[inline(always)]
    pub fn para_up(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 26)
    }
}
#[doc = "`CONF` register"]
pub struct CONF_SPEC;
unsafe impl crate::RegisterSpec for CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0100_0000;
}
