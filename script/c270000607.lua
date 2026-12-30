--Zerg Spawning Pool
--Zerg Spawning Pool
--scripted by Zedja
local COUNTER_EVOLUTION=0xe06
local CARD_ZERGLINGS=270000602
local s,id=GetID()
function s.initial_effect(c)
	c:EnableCounterPermit(COUNTER_EVOLUTION)
	c:SetCounterLimit(COUNTER_EVOLUTION,2)
	--Activate
	local e0=Effect.CreateEffect(c)
	e0:SetType(EFFECT_TYPE_ACTIVATE)
	e0:SetCode(EVENT_FREE_CHAIN)
	c:RegisterEffect(e0)
	--Each time "Zerg Zerglings" is Special Summoned to your field, place 1 Evolution Counter on this card
	local e1=Effect.CreateEffect(c)
	e1:SetType(EFFECT_TYPE_FIELD+EFFECT_TYPE_CONTINUOUS)
	e1:SetCode(EVENT_SPSUMMON_SUCCESS)
	e1:SetRange(LOCATION_SZONE)
	e1:SetOperation(s.ctop)
	c:RegisterEffect(e1)
	--"Zerg Zerglings" you control gains 400 ATK for each Evolution Counter on this card
	local e2=Effect.CreateEffect(c)
	e2:SetType(EFFECT_TYPE_FIELD)
	e2:SetCode(EFFECT_UPDATE_ATTACK)
	e2:SetRange(LOCATION_SZONE)
	e2:SetTargetRange(LOCATION_MZONE,0)
	e2:SetTarget(aux.TargetBoolFunction(Card.IsCode,CARD_ZERGLINGS))
	e2:SetValue(function(e,c) return e:GetHandler():GetCounter(COUNTER_EVOLUTION)*400 end)
	c:RegisterEffect(e2)
end
s.listed_names={CARD_ZERGLINGS}
s.counter_place_list={COUNTER_EVOLUTION}
function s.ctfilter(c,tp)
	return c:IsFaceup() and c:IsCode(CARD_ZERGLINGS) and c:IsControler(tp)
end
function s.ctop(e,tp,eg,ep,ev,re,r,rp)
	if eg:IsExists(s.ctfilter,1,nil,tp) then
		e:GetHandler():AddCounter(COUNTER_EVOLUTION,1)
	end
end
