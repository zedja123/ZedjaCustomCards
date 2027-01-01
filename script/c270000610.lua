--Zerg Ultralisk Cavern
--Zerg Ultralisk Cavern
--scripted by Zedja
local SET_ZERG=0xe06
local COUNTER_EVOLUTION=0xe06
local CARD_HATCHERY=270000606
local CARD_ULTRALISK=270000605
local s,id=GetID()
function s.initial_effect(c)
	c:EnableCounterPermit(COUNTER_EVOLUTION)
	c:SetCounterLimit(COUNTER_EVOLUTION,5)
	--You can only control 1 "Zerg Ultralisk Cavern"
	c:SetUniqueOnField(1,0,id)
	--Activate
	local e0=Effect.CreateEffect(c)
	e0:SetType(EFFECT_TYPE_ACTIVATE)
	e0:SetCode(EVENT_FREE_CHAIN)
	e0:SetHintTiming(0,TIMING_MAIN_END|TIMINGS_CHECK_MONSTER)
	c:RegisterEffect(e0)
	--If you control a face-up "Zerg" monster or "Zerg Hatchery", activate this card from your hand
	local e00=Effect.CreateEffect(c)
	e00:SetType(EFFECT_TYPE_SINGLE)
	e00:SetCode(EFFECT_TRAP_ACT_IN_HAND)
	e00:SetCondition(s.handcon)
	c:RegisterEffect(e00)
	--Each time a "Zerg" Fusion Monster(s) is Special Summoned to your field, place 1 Evolution Counter on this card
	local e1=Effect.CreateEffect(c)
	e1:SetType(EFFECT_TYPE_FIELD+EFFECT_TYPE_CONTINUOUS)
	e1:SetCode(EVENT_SPSUMMON_SUCCESS)
	e1:SetRange(LOCATION_SZONE)
	e1:SetOperation(s.ctop)
	c:RegisterEffect(e1)
	--1+: This card cannot be destroyed by battle
	local e2=Effect.CreateEffect(c)
	e2:SetType(EFFECT_TYPE_FIELD)
	e2:SetCode(EFFECT_INDESTRUCTABLE_BATTLE)
	e2:SetRange(LOCATION_SZONE)
	e2:SetTargetRange(LOCATION_MZONE,0)
	e2:SetCondition(function(e) return e:GetHandler():GetCounter(COUNTER_EVOLUTION)>=1 end)
	e2:SetTarget(s.unittg)
	e2:SetValue(1)
	c:RegisterEffect(e2)
	--3+: This card cannot be destroyed by your opponent's card effects
	local e3=Effect.CreateEffect(c)
	e3:SetType(EFFECT_TYPE_FIELD)
	e3:SetCode(EFFECT_INDESTRUCTABLE_EFFECT)
	e3:SetRange(LOCATION_SZONE)
	e3:SetTargetRange(LOCATION_MZONE,0)
	e3:SetCondition(function(e) return e:GetHandler():GetCounter(COUNTER_EVOLUTION)>=3 end)
	e3:SetTarget(s.unittg)
	e3:SetValue(aux.indoval)
	c:RegisterEffect(e3)
	--"Zerg Ultralisk" gains effects, based on the number of Evolution Counters: the last step is in its own script
end
s.listed_names={CARD_HATCHERY,CARD_ULTRALISK}
s.listed_series={SET_ZERG}
s.counter_place_list={COUNTER_EVOLUTION}
function s.actfilter(c)
	return c:IsFaceup() and ((c:IsMonster() and c:IsSetCard(SET_ZERG)) or c:IsCode(CARD_HATCHERY))
end
function s.handcon(e)
	return Duel.IsExistingMatchingCard(s.actfilter,e:GetHandlerPlayer(),LOCATION_ONFIELD,0,1,nil)
end
function s.ctfilter(c,tp)
	return c:IsFaceup() and c:IsSetCard(SET_ZERG) and c:IsFusionMonster() and c:IsControler(tp)
end
function s.ctop(e,tp,eg,ep,ev,re,r,rp)
	if eg:IsExists(s.ctfilter,1,nil,tp) then
		e:GetHandler():AddCounter(COUNTER_EVOLUTION,1)
	end
end
function s.unittg(e,c)
	return c:IsCode(CARD_ULTRALISK) and not c:IsDisabled()
end
