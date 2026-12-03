#[doc = "Register `LOG_SETTING` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LOG_SETTING` writer"]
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
    #[doc = "Bits 0:2 - bus moniter enable: \\[0\\]Core1,\\[1\\]core1,\\[2\\]dma"]
    #[inline(always)]
    pub fn log_ena(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - check_mode:0:write,1:word,2:halword,3:byte,4:doubleword,5:4word"]
    #[inline(always)]
    pub fn log_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bit 6 - mem_loop enable,1 means that loop write"]
    #[inline(always)]
    pub fn log_mem_loop_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - bus moniter enable: \\[0\\]Core1,\\[1\\]core1,\\[2\\]dma"]
    #[inline(always)]
    pub fn log_ena(&mut self) -> crate::FieldWriter<'_, LOG_SETTING_SPEC, 3> {
        <crate::FieldWriter<'_, LOG_SETTING_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:5 - check_mode:0:write,1:word,2:halword,3:byte,4:doubleword,5:4word"]
    #[inline(always)]
    pub fn log_mode(&mut self) -> crate::FieldWriter<'_, LOG_SETTING_SPEC, 3> {
        <crate::FieldWriter<'_, LOG_SETTING_SPEC, 3>>::new(self, 3)
    }
    #[doc = "Bit 6 - mem_loop enable,1 means that loop write"]
    #[inline(always)]
    pub fn log_mem_loop_enable(&mut self) -> crate::BitWriter<'_, LOG_SETTING_SPEC> {
        <crate::BitWriter<'_, LOG_SETTING_SPEC>>::new(self, 6)
    }
}
#[doc = "`LOG_SETTING` register"]
pub struct LOG_SETTING_SPEC;
unsafe impl crate::RegisterSpec for LOG_SETTING_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x40;
}
