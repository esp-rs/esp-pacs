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
#[doc = "Configures single_send mode.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum QUICK_SEND_SLOT {
    #[doc = "0: Select quick-send register pair 0."]
    Slot0 = 0,
    #[doc = "1: Select quick-send register pair 1."]
    Slot1 = 1,
    #[doc = "2: Select quick-send register pair 2."]
    Slot2 = 2,
    #[doc = "3: Select quick-send register pair 3."]
    Slot3 = 3,
    #[doc = "4: Select quick-send register pair 4."]
    Slot4 = 4,
    #[doc = "5: Select quick-send register pair 5."]
    Slot5 = 5,
    #[doc = "6: Select quick-send register pair 6."]
    Slot6 = 6,
}
impl From<QUICK_SEND_SLOT> for u8 {
    #[inline(always)]
    fn from(variant: QUICK_SEND_SLOT) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for QUICK_SEND_SLOT {
    type Ux = u8;
}
impl crate::IsEnum for QUICK_SEND_SLOT {}
impl crate::FieldReader<QUICK_SEND_SLOT> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<QUICK_SEND_SLOT> {
        match self.bits {
            0 => Some(QUICK_SEND_SLOT::Slot0),
            1 => Some(QUICK_SEND_SLOT::Slot1),
            2 => Some(QUICK_SEND_SLOT::Slot2),
            3 => Some(QUICK_SEND_SLOT::Slot3),
            4 => Some(QUICK_SEND_SLOT::Slot4),
            5 => Some(QUICK_SEND_SLOT::Slot5),
            6 => Some(QUICK_SEND_SLOT::Slot6),
            _ => None,
        }
    }
    #[doc = "Select quick-send register pair 0."]
    #[inline(always)]
    pub fn is_slot0(&self) -> bool {
        *self == QUICK_SEND_SLOT::Slot0
    }
    #[doc = "Select quick-send register pair 1."]
    #[inline(always)]
    pub fn is_slot1(&self) -> bool {
        *self == QUICK_SEND_SLOT::Slot1
    }
    #[doc = "Select quick-send register pair 2."]
    #[inline(always)]
    pub fn is_slot2(&self) -> bool {
        *self == QUICK_SEND_SLOT::Slot2
    }
    #[doc = "Select quick-send register pair 3."]
    #[inline(always)]
    pub fn is_slot3(&self) -> bool {
        *self == QUICK_SEND_SLOT::Slot3
    }
    #[doc = "Select quick-send register pair 4."]
    #[inline(always)]
    pub fn is_slot4(&self) -> bool {
        *self == QUICK_SEND_SLOT::Slot4
    }
    #[doc = "Select quick-send register pair 5."]
    #[inline(always)]
    pub fn is_slot5(&self) -> bool {
        *self == QUICK_SEND_SLOT::Slot5
    }
    #[doc = "Select quick-send register pair 6."]
    #[inline(always)]
    pub fn is_slot6(&self) -> bool {
        *self == QUICK_SEND_SLOT::Slot6
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, QUICK_SEND_SLOT>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Select quick-send register pair 0."]
    #[inline(always)]
    pub fn slot0(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_SLOT::Slot0)
    }
    #[doc = "Select quick-send register pair 1."]
    #[inline(always)]
    pub fn slot1(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_SLOT::Slot1)
    }
    #[doc = "Select quick-send register pair 2."]
    #[inline(always)]
    pub fn slot2(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_SLOT::Slot2)
    }
    #[doc = "Select quick-send register pair 3."]
    #[inline(always)]
    pub fn slot3(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_SLOT::Slot3)
    }
    #[doc = "Select quick-send register pair 4."]
    #[inline(always)]
    pub fn slot4(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_SLOT::Slot4)
    }
    #[doc = "Select quick-send register pair 5."]
    #[inline(always)]
    pub fn slot5(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_SLOT::Slot5)
    }
    #[doc = "Select quick-send register pair 6."]
    #[inline(always)]
    pub fn slot6(self) -> &'a mut REG::W {
        self.variant(QUICK_SEND_SLOT::Slot6)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - Configures single_send mode."]
    #[inline(always)]
    pub fn single_send_num(&self) -> crate::FieldReader<QUICK_SEND_SLOT> {
        <crate::FieldReader<QUICK_SEND_SLOT>>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 4:6 - Configures always_send mode."]
    #[inline(always)]
    pub fn always_send_num(&self) -> crate::FieldReader<QUICK_SEND_SLOT> {
        <crate::FieldReader<QUICK_SEND_SLOT>>::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - Set this bit to enable sending short packet with always_send mode."]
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
    #[doc = "Bits 0:2 - Configures single_send mode."]
    #[inline(always)]
    pub fn single_send_num(
        &mut self,
    ) -> crate::FieldWriter<'_, QUICK_SENT_SPEC, 3, QUICK_SEND_SLOT> {
        <crate::FieldWriter<'_, QUICK_SENT_SPEC, 3, QUICK_SEND_SLOT>>::new(self, 0)
    }
    #[doc = "Bit 3 - Set this bit to enable sending short packet with single_send mode."]
    #[inline(always)]
    pub fn single_send_en(&mut self) -> crate::BitWriter<'_, QUICK_SENT_SPEC> {
        <crate::BitWriter<'_, QUICK_SENT_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:6 - Configures always_send mode."]
    #[inline(always)]
    pub fn always_send_num(
        &mut self,
    ) -> crate::FieldWriter<'_, QUICK_SENT_SPEC, 3, QUICK_SEND_SLOT> {
        <crate::FieldWriter<'_, QUICK_SENT_SPEC, 3, QUICK_SEND_SLOT>>::new(self, 4)
    }
    #[doc = "Bit 7 - Set this bit to enable sending short packet with always_send mode."]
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
