#[doc = "Register `CONF0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "This field is used to select one of timers for channel %s. 0: select timer0 1: select timer1 2: select timer2 3: select timer3\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TIMER_SEL {
    #[doc = "0: Select timer 0."]
    Timer0 = 0,
    #[doc = "1: Select timer 1."]
    Timer1 = 1,
    #[doc = "2: Select timer 2."]
    Timer2 = 2,
    #[doc = "3: Select timer 3."]
    Timer3 = 3,
}
impl From<TIMER_SEL> for u8 {
    #[inline(always)]
    fn from(variant: TIMER_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TIMER_SEL {
    type Ux = u8;
}
impl crate::IsEnum for TIMER_SEL {}
impl crate::FieldReader<TIMER_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TIMER_SEL {
        match self.bits {
            0 => TIMER_SEL::Timer0,
            1 => TIMER_SEL::Timer1,
            2 => TIMER_SEL::Timer2,
            3 => TIMER_SEL::Timer3,
            _ => unreachable!(),
        }
    }
    #[doc = "Select timer 0."]
    #[inline(always)]
    pub fn is_timer0(&self) -> bool {
        *self == TIMER_SEL::Timer0
    }
    #[doc = "Select timer 1."]
    #[inline(always)]
    pub fn is_timer1(&self) -> bool {
        *self == TIMER_SEL::Timer1
    }
    #[doc = "Select timer 2."]
    #[inline(always)]
    pub fn is_timer2(&self) -> bool {
        *self == TIMER_SEL::Timer2
    }
    #[doc = "Select timer 3."]
    #[inline(always)]
    pub fn is_timer3(&self) -> bool {
        *self == TIMER_SEL::Timer3
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, TIMER_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Select timer 0."]
    #[inline(always)]
    pub fn timer0(self) -> &'a mut REG::W {
        self.variant(TIMER_SEL::Timer0)
    }
    #[doc = "Select timer 1."]
    #[inline(always)]
    pub fn timer1(self) -> &'a mut REG::W {
        self.variant(TIMER_SEL::Timer1)
    }
    #[doc = "Select timer 2."]
    #[inline(always)]
    pub fn timer2(self) -> &'a mut REG::W {
        self.variant(TIMER_SEL::Timer2)
    }
    #[doc = "Select timer 3."]
    #[inline(always)]
    pub fn timer3(self) -> &'a mut REG::W {
        self.variant(TIMER_SEL::Timer3)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - This field is used to select one of timers for channel %s. 0: select timer0 1: select timer1 2: select timer2 3: select timer3"]
    #[inline(always)]
    pub fn timer_sel(&self) -> crate::FieldReader<TIMER_SEL> {
        <crate::FieldReader<TIMER_SEL>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Set this bit to enable signal output on channel %s."]
    #[inline(always)]
    pub fn sig_out_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - This bit is used to control the output value when channel %s is inactive (when LEDC_SIG_OUT_EN_CH%s is 0)."]
    #[inline(always)]
    pub fn idle_lv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 5:14 - This register is used to configure the maximum times of overflow minus 1. The LEDC_OVF_CNT_CH%s_INT interrupt will be triggered when channel %s overflows for (LEDC_OVF_NUM_CH%s + 1) times."]
    #[inline(always)]
    pub fn ovf_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 5) & 0x03ff) as u16)
    }
    #[doc = "Bit 15 - This bit is used to enable the ovf_cnt of channel %s."]
    #[inline(always)]
    pub fn ovf_cnt_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 17 - This is the status bit of LEDC_OVF_CNT_RESET_CH%s."]
    #[inline(always)]
    pub fn ovf_cnt_reset_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - This field is used to select one of timers for channel %s. 0: select timer0 1: select timer1 2: select timer2 3: select timer3"]
    #[inline(always)]
    pub fn timer_sel(&mut self) -> crate::FieldWriter<'_, CONF0_SPEC, 2, TIMER_SEL, crate::Safe> {
        <crate::FieldWriter<'_, CONF0_SPEC, 2, TIMER_SEL, crate::Safe>>::new(self, 0)
    }
    #[doc = "Bit 2 - Set this bit to enable signal output on channel %s."]
    #[inline(always)]
    pub fn sig_out_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - This bit is used to control the output value when channel %s is inactive (when LEDC_SIG_OUT_EN_CH%s is 0)."]
    #[inline(always)]
    pub fn idle_lv(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - This bit is used to update LEDC_HPOINT_CH%s, LEDC_DUTY_START_CH%s, LEDC_SIG_OUT_EN_CH%s, LEDC_TIMER_SEL_CH%s, LEDC_DUTY_NUM_CH%s, LEDC_DUTY_CYCLE_CH%s, LEDC_DUTY_SCALE_CH%s, LEDC_DUTY_INC_CH%s, and LEDC_OVF_CNT_EN_CH%s fields for channel %s, and will be automatically cleared by hardware."]
    #[inline(always)]
    pub fn para_up(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:14 - This register is used to configure the maximum times of overflow minus 1. The LEDC_OVF_CNT_CH%s_INT interrupt will be triggered when channel %s overflows for (LEDC_OVF_NUM_CH%s + 1) times."]
    #[inline(always)]
    pub fn ovf_num(&mut self) -> crate::FieldWriter<'_, CONF0_SPEC, 10, u16> {
        <crate::FieldWriter<'_, CONF0_SPEC, 10, u16>>::new(self, 5)
    }
    #[doc = "Bit 15 - This bit is used to enable the ovf_cnt of channel %s."]
    #[inline(always)]
    pub fn ovf_cnt_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Set this bit to reset the ovf_cnt of channel %s."]
    #[inline(always)]
    pub fn ovf_cnt_reset(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - This is the status bit of LEDC_OVF_CNT_RESET_CH%s."]
    #[inline(always)]
    pub fn ovf_cnt_reset_st(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 17)
    }
}
#[doc = "`CONF0` register"]
pub struct CONF0_SPEC;
unsafe impl crate::RegisterSpec for CONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
