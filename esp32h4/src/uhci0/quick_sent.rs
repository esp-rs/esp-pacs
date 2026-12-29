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
pub enum QUICK_SEND_REG {
    #[doc = "0: Select Q0 register."]
    Q0 = 0,
    #[doc = "1: Select Q1 register."]
    Q1 = 1,
    #[doc = "2: Select Q2 register."]
    Q2 = 2,
    #[doc = "3: Select Q3 register."]
    Q3 = 3,
    #[doc = "4: Select Q4 register."]
    Q4 = 4,
    #[doc = "5: Select Q5 register."]
    Q5 = 5,
    #[doc = "6: Select Q6 register."]
    Q6 = 6,
}
impl From<QUICK_SEND_REG> for u8 {
    #[inline(always)]
    fn from(variant: QUICK_SEND_REG) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for QUICK_SEND_REG {
    type Ux = u8;
}
impl crate::IsEnum for QUICK_SEND_REG {}
impl crate::FieldReader<QUICK_SEND_REG> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<QUICK_SEND_REG> {
        match self.bits {
            0 => Some(QUICK_SEND_REG::Q0),
            1 => Some(QUICK_SEND_REG::Q1),
            2 => Some(QUICK_SEND_REG::Q2),
            3 => Some(QUICK_SEND_REG::Q3),
            4 => Some(QUICK_SEND_REG::Q4),
            5 => Some(QUICK_SEND_REG::Q5),
            6 => Some(QUICK_SEND_REG::Q6),
            _ => None,
        }
    }
    #[doc = "Select Q0 register."]
    #[inline(always)]
    pub fn is_q0(&self) -> bool {
        *self == QUICK_SEND_REG::Q0
    }
    #[doc = "Select Q1 register."]
    #[inline(always)]
    pub fn is_q1(&self) -> bool {
        *self == QUICK_SEND_REG::Q1
    }
    #[doc = "Select Q2 register."]
    #[inline(always)]
    pub fn is_q2(&self) -> bool {
        *self == QUICK_SEND_REG::Q2
    }
    #[doc = "Select Q3 register."]
    #[inline(always)]
    pub fn is_q3(&self) -> bool {
        *self == QUICK_SEND_REG::Q3
    }
    #[doc = "Select Q4 register."]
    #[inline(always)]
    pub fn is_q4(&self) -> bool {
        *self == QUICK_SEND_REG::Q4
    }
    #[doc = "Select Q5 register."]
    #[inline(always)]
    pub fn is_q5(&self) -> bool {
        *self == QUICK_SEND_REG::Q5
    }
    #[doc = "Select Q6 register."]
    #[inline(always)]
    pub fn is_q6(&self) -> bool {
        *self == QUICK_SEND_REG::Q6
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, QUICK_SEND_REG>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Select Q0 register."]
    #[inline(always)]
    pub fn q0(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_REG::Q0)
    }
    #[doc = "Select Q1 register."]
    #[inline(always)]
    pub fn q1(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_REG::Q1)
    }
    #[doc = "Select Q2 register."]
    #[inline(always)]
    pub fn q2(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_REG::Q2)
    }
    #[doc = "Select Q3 register."]
    #[inline(always)]
    pub fn q3(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_REG::Q3)
    }
    #[doc = "Select Q4 register."]
    #[inline(always)]
    pub fn q4(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_REG::Q4)
    }
    #[doc = "Select Q5 register."]
    #[inline(always)]
    pub fn q5(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_REG::Q5)
    }
    #[doc = "Select Q6 register."]
    #[inline(always)]
    pub fn q6(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_REG::Q6)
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
    pub fn single_send_num(&self) -> crate::FieldReader<QUICK_SEND_REG> {
        <crate::FieldReader<QUICK_SEND_REG>>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 4:6 - Configures the source of data to be transmitted in always_send mode.\\\\ 0: Q0 register\\\\ 1: Q1 register\\\\ 2: Q2 register\\\\ 3: Q3 register\\\\ 4: Q4 register\\\\ 5: Q5 register\\\\ 6: Q6 register\\\\ 7: Invalid. No effect\\\\"]
    #[inline(always)]
    pub fn always_send_num(&self) -> crate::FieldReader<QUICK_SEND_REG> {
        <crate::FieldReader<QUICK_SEND_REG>>::new(((self.bits >> 4) & 7) as u8)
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
    ) -> crate::FieldWriter<'_, QUICK_SENT_SPEC, 3, QUICK_SEND_REG> {
        <crate::FieldWriter<'_, QUICK_SENT_SPEC, 3, QUICK_SEND_REG>>::new(self, 0)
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
    ) -> crate::FieldWriter<'_, QUICK_SENT_SPEC, 3, QUICK_SEND_REG> {
        <crate::FieldWriter<'_, QUICK_SENT_SPEC, 3, QUICK_SEND_REG>>::new(self, 4)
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
