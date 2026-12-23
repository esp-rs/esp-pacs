#[doc = "Register `QUICK_SENT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `QUICK_SENT` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the source of data to be transmitted in single_send mode.\\\\ 0: Q0 register\\\\ 1: Q1 register\\\\ 2: Q2 register\\\\ 3: Q3 register\\\\ 4: Q4 register\\\\ 5: Q5 register\\\\ 6: Q6 register\\\\ 7: Invalid. No effect\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum QUICK_SEND_QUEUE {
    #[doc = "0: Q0 register."]
    Q0 = 0,
    #[doc = "1: Q1 register."]
    Q1 = 1,
    #[doc = "2: Q2 register."]
    Q2 = 2,
    #[doc = "3: Q3 register."]
    Q3 = 3,
    #[doc = "4: Q4 register."]
    Q4 = 4,
    #[doc = "5: Q5 register."]
    Q5 = 5,
    #[doc = "6: Q6 register."]
    Q6 = 6,
}
impl From<QUICK_SEND_QUEUE> for u8 {
    #[inline(always)]
    fn from(variant: QUICK_SEND_QUEUE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for QUICK_SEND_QUEUE {
    type Ux = u8;
}
impl crate::IsEnum for QUICK_SEND_QUEUE {}
impl crate::FieldReader<QUICK_SEND_QUEUE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<QUICK_SEND_QUEUE> {
        match self.bits {
            0 => Some(QUICK_SEND_QUEUE::Q0),
            1 => Some(QUICK_SEND_QUEUE::Q1),
            2 => Some(QUICK_SEND_QUEUE::Q2),
            3 => Some(QUICK_SEND_QUEUE::Q3),
            4 => Some(QUICK_SEND_QUEUE::Q4),
            5 => Some(QUICK_SEND_QUEUE::Q5),
            6 => Some(QUICK_SEND_QUEUE::Q6),
            _ => None,
        }
    }
    #[doc = "Q0 register."]
    #[inline(always)]
    pub fn is_q0(&self) -> bool {
        *self == QUICK_SEND_QUEUE::Q0
    }
    #[doc = "Q1 register."]
    #[inline(always)]
    pub fn is_q1(&self) -> bool {
        *self == QUICK_SEND_QUEUE::Q1
    }
    #[doc = "Q2 register."]
    #[inline(always)]
    pub fn is_q2(&self) -> bool {
        *self == QUICK_SEND_QUEUE::Q2
    }
    #[doc = "Q3 register."]
    #[inline(always)]
    pub fn is_q3(&self) -> bool {
        *self == QUICK_SEND_QUEUE::Q3
    }
    #[doc = "Q4 register."]
    #[inline(always)]
    pub fn is_q4(&self) -> bool {
        *self == QUICK_SEND_QUEUE::Q4
    }
    #[doc = "Q5 register."]
    #[inline(always)]
    pub fn is_q5(&self) -> bool {
        *self == QUICK_SEND_QUEUE::Q5
    }
    #[doc = "Q6 register."]
    #[inline(always)]
    pub fn is_q6(&self) -> bool {
        *self == QUICK_SEND_QUEUE::Q6
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, QUICK_SEND_QUEUE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Q0 register."]
    #[inline(always)]
    pub fn q0(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_QUEUE::Q0)
    }
    #[doc = "Q1 register."]
    #[inline(always)]
    pub fn q1(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_QUEUE::Q1)
    }
    #[doc = "Q2 register."]
    #[inline(always)]
    pub fn q2(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_QUEUE::Q2)
    }
    #[doc = "Q3 register."]
    #[inline(always)]
    pub fn q3(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_QUEUE::Q3)
    }
    #[doc = "Q4 register."]
    #[inline(always)]
    pub fn q4(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_QUEUE::Q4)
    }
    #[doc = "Q5 register."]
    #[inline(always)]
    pub fn q5(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_QUEUE::Q5)
    }
    #[doc = "Q6 register."]
    #[inline(always)]
    pub fn q6(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_QUEUE::Q6)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - Configures the source of data to be transmitted in single_send mode.\\\\ 0: Q0 register\\\\ 1: Q1 register\\\\ 2: Q2 register\\\\ 3: Q3 register\\\\ 4: Q4 register\\\\ 5: Q5 register\\\\ 6: Q6 register\\\\ 7: Invalid. No effect\\\\"]
    #[inline(always)]
    pub fn single_send_num(&self) -> crate::FieldReader<QUICK_SEND_QUEUE> {
        <crate::FieldReader<QUICK_SEND_QUEUE>>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 4:6 - Configures the source of data to be transmitted in always_send mode.\\\\ 0: Q0 register\\\\ 1: Q1 register\\\\ 2: Q2 register\\\\ 3: Q3 register\\\\ 4: Q4 register\\\\ 5: Q5 register\\\\ 6: Q6 register\\\\ 7: Invalid. No effect\\\\"]
    #[inline(always)]
    pub fn always_send_num(&self) -> crate::FieldReader<QUICK_SEND_QUEUE> {
        <crate::FieldReader<QUICK_SEND_QUEUE>>::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - Configures whether or not to enable always_send mode.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn always_send_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Configures the source of data to be transmitted in single_send mode.\\\\ 0: Q0 register\\\\ 1: Q1 register\\\\ 2: Q2 register\\\\ 3: Q3 register\\\\ 4: Q4 register\\\\ 5: Q5 register\\\\ 6: Q6 register\\\\ 7: Invalid. No effect\\\\"]
    #[inline(always)]
    pub fn single_send_num(
        &mut self,
    ) -> crate::FieldWriter<'_, QUICK_SENT_SPEC, 3, QUICK_SEND_QUEUE> {
        <crate::FieldWriter<'_, QUICK_SENT_SPEC, 3, QUICK_SEND_QUEUE>>::new(self, 0)
    }
    #[doc = "Bit 3 - Write 1 to enable single_send mode."]
    #[inline(always)]
    pub fn single_send_en(&mut self) -> crate::BitWriter<'_, QUICK_SENT_SPEC> {
        <crate::BitWriter<'_, QUICK_SENT_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:6 - Configures the source of data to be transmitted in always_send mode.\\\\ 0: Q0 register\\\\ 1: Q1 register\\\\ 2: Q2 register\\\\ 3: Q3 register\\\\ 4: Q4 register\\\\ 5: Q5 register\\\\ 6: Q6 register\\\\ 7: Invalid. No effect\\\\"]
    #[inline(always)]
    pub fn always_send_num(
        &mut self,
    ) -> crate::FieldWriter<'_, QUICK_SENT_SPEC, 3, QUICK_SEND_QUEUE> {
        <crate::FieldWriter<'_, QUICK_SENT_SPEC, 3, QUICK_SEND_QUEUE>>::new(self, 4)
    }
    #[doc = "Bit 7 - Configures whether or not to enable always_send mode.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn always_send_en(&mut self) -> crate::BitWriter<'_, QUICK_SENT_SPEC> {
        <crate::BitWriter<'_, QUICK_SENT_SPEC>>::new(self, 7)
    }
}
#[doc = "`QUICK_SENT` register"]
pub struct QUICK_SENT_SPEC;
unsafe impl crate::RegisterSpec for QUICK_SENT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
