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
#[doc = "Configures the behavior when the signal input of channel %s detects a negative edge.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum EDGE_MODE {
    #[doc = "1: Increase the counter"]
    Increment = 1,
    #[doc = "2: Decrease the counter"]
    Decrement = 2,
    #[doc = "0: No effect on counter"]
    Hold      = 0,
}
impl From<EDGE_MODE> for u8 {
    #[inline(always)]
    fn from(variant: EDGE_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for EDGE_MODE {
    type Ux = u8;
}
impl crate::IsEnum for EDGE_MODE {}
impl crate::FieldReader<EDGE_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> EDGE_MODE {
        match self.bits {
            1 => EDGE_MODE::Increment,
            2 => EDGE_MODE::Decrement,
            _ => EDGE_MODE::Hold,
        }
    }
    #[doc = "Increase the counter"]
    #[inline(always)]
    pub fn is_increment(&self) -> bool {
        *self == EDGE_MODE::Increment
    }
    #[doc = "Decrease the counter"]
    #[inline(always)]
    pub fn is_decrement(&self) -> bool {
        *self == EDGE_MODE::Decrement
    }
    #[doc = "No effect on counter"]
    #[inline(always)]
    pub fn is_hold(&self) -> bool {
        matches!(self.variant(), EDGE_MODE::Hold)
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, EDGE_MODE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Increase the counter"]
    #[inline(always)]
    pub fn increment(self) -> &'a mut REG::W {
        self.variant(EDGE_MODE::Increment)
    }
    #[doc = "Decrease the counter"]
    #[inline(always)]
    pub fn decrement(self) -> &'a mut REG::W {
        self.variant(EDGE_MODE::Decrement)
    }
    #[doc = "No effect on counter"]
    #[inline(always)]
    pub fn hold(self) -> &'a mut REG::W {
        self.variant(EDGE_MODE::Hold)
    }
}
#[doc = "Configures how the CHn_POS_MODE/CHn_NEG_MODE settings will be modified when the control signal is high.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CTRL_MODE {
    #[doc = "0: No modification"]
    Keep    = 0,
    #[doc = "1: Invert behavior (increase -> decrease"]
    Reverse = 1,
    #[doc = "2: Inhibit counter modification"]
    Disable = 2,
}
impl From<CTRL_MODE> for u8 {
    #[inline(always)]
    fn from(variant: CTRL_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CTRL_MODE {
    type Ux = u8;
}
impl crate::IsEnum for CTRL_MODE {}
impl crate::FieldReader<CTRL_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CTRL_MODE {
        match self.bits {
            0 => CTRL_MODE::Keep,
            1 => CTRL_MODE::Reverse,
            _ => CTRL_MODE::Disable,
        }
    }
    #[doc = "No modification"]
    #[inline(always)]
    pub fn is_keep(&self) -> bool {
        *self == CTRL_MODE::Keep
    }
    #[doc = "Invert behavior (increase -> decrease"]
    #[inline(always)]
    pub fn is_reverse(&self) -> bool {
        *self == CTRL_MODE::Reverse
    }
    #[doc = "Inhibit counter modification"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        matches!(self.variant(), CTRL_MODE::Disable)
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CTRL_MODE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "No modification"]
    #[inline(always)]
    pub fn keep(self) -> &'a mut REG::W {
        self.variant(CTRL_MODE::Keep)
    }
    #[doc = "Invert behavior (increase -> decrease"]
    #[inline(always)]
    pub fn reverse(self) -> &'a mut REG::W {
        self.variant(CTRL_MODE::Reverse)
    }
    #[doc = "Inhibit counter modification"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut REG::W {
        self.variant(CTRL_MODE::Disable)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:9 - Configures the maximum threshold for the filter. Any pulses with width less than this will be ignored when the filter is enabled. \\\\ Measurement unit: APB_CLK cycles.\\\\"]
    #[inline(always)]
    pub fn filter_thres(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bit 10 - This is the enable bit for unit %s's input filter."]
    #[inline(always)]
    pub fn filter_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - This is the enable bit for unit %s's zero comparator."]
    #[inline(always)]
    pub fn thr_zero_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - This is the enable bit for unit %s's thr_h_lim comparator. Configures it to enable the high limit interrupt."]
    #[inline(always)]
    pub fn thr_h_lim_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - This is the enable bit for unit %s's thr_l_lim comparator. Configures it to enable the low limit interrupt."]
    #[inline(always)]
    pub fn thr_l_lim_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - This is the enable bit for unit %s's thres0 comparator."]
    #[inline(always)]
    pub fn thr_thres0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - This is the enable bit for unit %s's thres1 comparator."]
    #[inline(always)]
    pub fn thr_thres1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Configures the behavior when the signal input of channel (0-1) detects a negative edge."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_NEG_MODE` field.</div>"]
    #[inline(always)]
    pub fn ch_neg_mode(&self, n: u8) -> crate::FieldReader<EDGE_MODE> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldReader<EDGE_MODE>>::new(((self.bits >> (n * 8 + 16)) & 3) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures the behavior when the signal input of channel (0-1) detects a negative edge."]
    #[inline(always)]
    pub fn ch_neg_mode_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader<EDGE_MODE>> {
        crate::FieldArrayIter::new(self.bits, 16, 8, 3, 2)
    }
    #[doc = "Configures the behavior when the signal input of channel (0-1) detects a positive edge."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_POS_MODE` field.</div>"]
    #[inline(always)]
    pub fn ch_pos_mode(&self, n: u8) -> crate::FieldReader<EDGE_MODE> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldReader<EDGE_MODE>>::new(((self.bits >> (n * 8 + 18)) & 3) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures the behavior when the signal input of channel (0-1) detects a positive edge."]
    #[inline(always)]
    pub fn ch_pos_mode_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader<EDGE_MODE>> {
        crate::FieldArrayIter::new(self.bits, 18, 8, 3, 2)
    }
    #[doc = "Configures how the CHn_POS_MODE/CHn_NEG_MODE settings will be modified when the control signal is high."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_HCTRL_MODE` field.</div>"]
    #[inline(always)]
    pub fn ch_hctrl_mode(&self, n: u8) -> crate::FieldReader<CTRL_MODE> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldReader<CTRL_MODE>>::new(((self.bits >> (n * 8 + 20)) & 3) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures how the CHn_POS_MODE/CHn_NEG_MODE settings will be modified when the control signal is high."]
    #[inline(always)]
    pub fn ch_hctrl_mode_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader<CTRL_MODE>> {
        crate::FieldArrayIter::new(self.bits, 20, 8, 3, 2)
    }
    #[doc = "Configures how the CHn_POS_MODE/CHn_NEG_MODE settings will be modified when the control signal is low."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_LCTRL_MODE` field.</div>"]
    #[inline(always)]
    pub fn ch_lctrl_mode(&self, n: u8) -> crate::FieldReader<CTRL_MODE> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldReader<CTRL_MODE>>::new(((self.bits >> (n * 8 + 22)) & 3) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures how the CHn_POS_MODE/CHn_NEG_MODE settings will be modified when the control signal is low."]
    #[inline(always)]
    pub fn ch_lctrl_mode_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader<CTRL_MODE>> {
        crate::FieldArrayIter::new(self.bits, 22, 8, 3, 2)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:9 - Configures the maximum threshold for the filter. Any pulses with width less than this will be ignored when the filter is enabled. \\\\ Measurement unit: APB_CLK cycles.\\\\"]
    #[inline(always)]
    pub fn filter_thres(&mut self) -> crate::FieldWriter<'_, CONF0_SPEC, 10, u16> {
        <crate::FieldWriter<'_, CONF0_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bit 10 - This is the enable bit for unit %s's input filter."]
    #[inline(always)]
    pub fn filter_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - This is the enable bit for unit %s's zero comparator."]
    #[inline(always)]
    pub fn thr_zero_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - This is the enable bit for unit %s's thr_h_lim comparator. Configures it to enable the high limit interrupt."]
    #[inline(always)]
    pub fn thr_h_lim_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - This is the enable bit for unit %s's thr_l_lim comparator. Configures it to enable the low limit interrupt."]
    #[inline(always)]
    pub fn thr_l_lim_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - This is the enable bit for unit %s's thres0 comparator."]
    #[inline(always)]
    pub fn thr_thres0_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - This is the enable bit for unit %s's thres1 comparator."]
    #[inline(always)]
    pub fn thr_thres1_en(&mut self) -> crate::BitWriter<'_, CONF0_SPEC> {
        <crate::BitWriter<'_, CONF0_SPEC>>::new(self, 15)
    }
    #[doc = "Configures the behavior when the signal input of channel (0-1) detects a negative edge."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_NEG_MODE` field.</div>"]
    #[inline(always)]
    pub fn ch_neg_mode(
        &mut self,
        n: u8,
    ) -> crate::FieldWriter<'_, CONF0_SPEC, 2, EDGE_MODE, crate::Safe> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldWriter<'_, CONF0_SPEC, 2, EDGE_MODE, crate::Safe>>::new(self, n * 8 + 16)
    }
    #[doc = "Configures the behavior when the signal input of channel (0-1) detects a positive edge."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_POS_MODE` field.</div>"]
    #[inline(always)]
    pub fn ch_pos_mode(
        &mut self,
        n: u8,
    ) -> crate::FieldWriter<'_, CONF0_SPEC, 2, EDGE_MODE, crate::Safe> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldWriter<'_, CONF0_SPEC, 2, EDGE_MODE, crate::Safe>>::new(self, n * 8 + 18)
    }
    #[doc = "Configures how the CHn_POS_MODE/CHn_NEG_MODE settings will be modified when the control signal is high."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_HCTRL_MODE` field.</div>"]
    #[inline(always)]
    pub fn ch_hctrl_mode(
        &mut self,
        n: u8,
    ) -> crate::FieldWriter<'_, CONF0_SPEC, 2, CTRL_MODE, crate::Safe> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldWriter<'_, CONF0_SPEC, 2, CTRL_MODE, crate::Safe>>::new(self, n * 8 + 20)
    }
    #[doc = "Configures how the CHn_POS_MODE/CHn_NEG_MODE settings will be modified when the control signal is low."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_LCTRL_MODE` field.</div>"]
    #[inline(always)]
    pub fn ch_lctrl_mode(
        &mut self,
        n: u8,
    ) -> crate::FieldWriter<'_, CONF0_SPEC, 2, CTRL_MODE, crate::Safe> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldWriter<'_, CONF0_SPEC, 2, CTRL_MODE, crate::Safe>>::new(self, n * 8 + 22)
    }
}
#[doc = "`CONF0` register"]
pub struct CONF0_SPEC;
unsafe impl crate::RegisterSpec for CONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3c10;
}
